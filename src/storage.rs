//! Two rotating snapshots in the level save. Disk I/O belongs to Horizon's
//! save cycle. The legacy sidecars remain readable and get a shutdown backup.
use crate::economy::Save;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, ConfigFileError, ConfigFiles,
    ConfigPath, Holder, ServerHost, Tag,
};

pub const SEED: i64 = 6108204737921953;
fn path(name: &str) -> ConfigPath {
    ConfigPath::new(name).expect("constant valid path")
}
const SLOTS: [[&str; 2]; 2] = [
    ["state-a.json", "state-b.json"],
    ["second-a.json", "second-b.json"],
];

const fn snapshot(name: &'static str) -> AttachmentType<Vec<u8>> {
    AttachmentType {
        namespace: "singularity_works",
        name,
        default: Vec::new,
        codec: Some(AttachmentCodec {
            encode: |bytes| Ok([("sw_snapshot".into(), Tag::ByteArray(bytes.clone()))].into()),
            decode: |tag: &Compound| match tag.get(&"sw_snapshot".into()) {
                Some(Tag::ByteArray(bytes)) if bytes.len() <= 65536 => Ok(bytes.clone()),
                _ => Err(AttachmentError::Decode),
            },
        }),
        sync: false,
        copy_on_death: false,
    }
}
static LIVE: [[AttachmentType<Vec<u8>>; 2]; 2] = [
    [snapshot("slot_a"), snapshot("slot_b")],
    [snapshot("second_a"), snapshot("second_b")],
];
static SCORE: AttachmentType<Vec<u8>> = snapshot("studio_score");

pub fn cues(host: &mut dyn ServerHost, bytes: &[u8]) {
    let _ = SCORE.set(host, Holder::Level, bytes.to_vec());
}

fn checksum(payload: &[u8]) -> u64 {
    payload.iter().fold(0xcbf29ce484222325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}
fn encode(s: &Save, seq: u64) -> Option<Vec<u8>> {
    let body = serde_json::to_vec(&(seq, s)).ok()?;
    let mut result = format!("[{},", checksum(&body)).into_bytes();
    result.extend_from_slice(&body);
    result.push(b']');
    Some(result)
}
fn decode(src: &[u8]) -> Option<(u64, Save)> {
    if src.len() > 65536 {
        return None;
    }
    let (check, (seq, s)) = serde_json::from_slice::<(u64, (u64, Save))>(src).ok()?;
    let payload = serde_json::to_vec(&(seq, &s)).ok()?;
    if !s.valid() || seq == 0 || checksum(&payload) != check {
        return None;
    }
    Some((seq, s))
}
pub fn marked(files: &dyn ConfigFiles) -> bool {
    files
        .read(&path("island.txt"))
        .is_ok_and(|v| v == b"SW-1\n")
}
pub fn load(host: &mut dyn ServerHost, second: bool) -> Result<(u64, Save, bool), ()> {
    let mut candidates = Vec::new();
    for (i, slot) in LIVE[second as usize].iter().enumerate() {
        match slot.get_existing(&mut *host, Holder::Level) {
            Ok(Some(bytes)) => candidates.push((i, bytes)),
            Ok(None) => {}
            Err(AttachmentError::Decode) => candidates.push((i, Vec::new())),
            Err(_) => return Err(()),
        }
    }
    for (i, name) in SLOTS[second as usize].iter().enumerate() {
        match host.world_data_files().read(&path(name)) {
            Ok(data) => candidates.push((i, data)),
            Err(ConfigFileError::NotFound) => {}
            Err(_) => return Err(()),
        }
    }
    newest(candidates)
}
fn newest(candidates: Vec<(usize, Vec<u8>)>) -> Result<(u64, Save, bool), ()> {
    let mut bad = false;
    let mut best: Option<(u64, Save)> = None;
    for (i, bytes) in candidates {
        if let Some((seq, state)) = decode(&bytes)
            && (seq % 2) as usize == i
        {
            if best.as_ref().is_none_or(|(n, _)| seq > *n) {
                best = Some((seq, state));
            }
        } else {
            bad = true;
        }
    }
    match best {
        Some((seq, s)) => Ok((seq, s, bad)),
        None if !bad => Ok((0, Save::default(), false)),
        _ => Err(()),
    }
}
pub fn checkpoint(
    host: &mut dyn ServerHost,
    s: &Save,
    seq: &mut u64,
    second: bool,
) -> Result<(), ()> {
    let next = seq.checked_add(1).ok_or(())?;
    let bytes = encode(s, next).ok_or(())?;
    if bytes.len() > 65536 {
        return Err(());
    }
    LIVE[second as usize][(next % 2) as usize]
        .set(host, Holder::Level, bytes)
        .map_err(|_| ())?;
    *seq = next;
    Ok(())
}

pub fn archive(files: &dyn ConfigFiles, s: &Save, seq: u64, second: bool) {
    if let Some(bytes) = encode(s, seq)
        && bytes.len() <= 65536
        && seq > 0
    {
        let _ = files.write(&path(SLOTS[second as usize][(seq % 2) as usize]), &bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn newest_valid_level_or_sidecar_wins_and_bad_data_is_never_a_fresh_game() {
        let s = Save::default();
        let a = encode(&s, 18).unwrap();
        let b = encode(&s, 19).unwrap();
        let c = encode(&s, 20).unwrap();
        let test = newest(vec![(0, a), (1, b.clone()), (0, c.clone())]).unwrap();
        assert_eq!((test.0, test.2), (20, false));
        let test = newest(vec![(0, b.clone()), (0, c)]).unwrap();
        assert_eq!((test.0, test.2), (20, true));
        assert!(newest(vec![(0, b), (1, vec![0, 1])]).is_err());
        assert_eq!(newest(vec![]).unwrap().0, 0);
    }
    // Produced by selling, feeding and buying a drill in an isolated 1.0.0
    // Bazzite client. Keep the exact bytes, including that release's checksum.
    #[test]
    fn a_real_first_release_checkpoint_can_reach_the_lift() {
        let old=br#"[16756702663202575892,[14,{"version":1,"tier":0,"drill":1,"price":0,"drones":0,"credits":6,"lifetime":14,"cargo":[0,0,0,0],"taps":12,"sold":14,"feeds":1,"shipments":0,"scans":0,"meals":1,"jobs":0,"signals":0,"lessons":0,"stars":0,"active_ticks":375,"drone_ticks":0,"work":0,"ore":2,"grade":0,"drought":[1,6,0,2],"wants":1,"tastes":[100,0,0,0],"gifts":[0,1,0,0],"bonds":1,"streak":1,"bonus":6,"insight":0,"forecast":0,"weather_left":0,"front_in":13,"front_no":0,"job_kind":0,"job_load":16,"job_mult":7,"beacon":0,"surveying":false,"misses":0,"total_misses":0,"last_meal":0,"appearance":6108204737921953,"sales":1}]]"#;
        let (seq, save) = decode(old).unwrap();
        assert_eq!(
            (
                seq,
                save.drill,
                save.credits,
                save.feeds,
                save.sold,
                save.taps
            ),
            (14, 1, 6, 1, 14, 12)
        );
        assert!(save.below.empty());
        assert_eq!(encode(&save, seq).unwrap(), old);
        let mut g = crate::economy::Game::new(save);
        g.enter();
        assert!(g.s.below.trip.is_some());
        let current = encode(&g.s, seq + 1).unwrap();
        assert_eq!(decode(&current), Some((15, g.s)));
    }

    #[test]
    fn damaged_checkpoints_are_rejected() {
        let state = Save {
            credits: u128::MAX - 20,
            lifetime: 1u128 << 91,
            ..Save::default()
        };
        let mut bytes = encode(&state, 10).unwrap();
        assert_eq!(decode(&bytes), Some((10, state)));
        bytes[4] = if bytes[4] == b'1' { b'2' } else { b'1' };
        assert!(decode(&bytes).is_none());
        assert!(decode(&bytes[..bytes.len() / 2]).is_none());
        assert!(
            decode(
                &encode(
                    &Save {
                        tier: 41,
                        ..Default::default()
                    },
                    2
                )
                .unwrap()
            )
            .is_none()
        );
    }
}

// SW-2 has an independent level attachment. Horizon owns the blocks and
// inventory. These pages track only the colony, its claim mask and journeys.
use crate::hunger::Hunger;
static COVE: [AttachmentType<Vec<u8>>; 2] = [snapshot("cove_a"), snapshot("cove_b")];
static TAIL: [AttachmentType<Vec<u8>>; 2] = [snapshot("stream_a"), snapshot("stream_b")];
const PAGE: usize = 65536;
const MAX_COVE: usize = PAGE * 2 - 2;
pub fn is_cove(files: &dyn ConfigFiles) -> bool {
    files
        .read(&path("island.txt"))
        .is_ok_and(|v| v == b"SW-2\n")
}
pub(crate) fn pack_cove(s: &Save, h: &Hunger, seq: u64) -> Option<Vec<u8>> {
    let body = serde_json::to_vec(&(seq, s, h)).ok()?;
    let mut data = format!("[{},", checksum(&body)).into_bytes();
    data.extend_from_slice(&body);
    data.push(b']');
    (data.len() <= MAX_COVE).then_some(data)
}
pub(crate) fn read_cove(data: &[u8]) -> Option<(u64, Save, Hunger)> {
    if data.len() > MAX_COVE || data.first() != Some(&b'[') || data.last() != Some(&b']') {
        return None;
    }
    let i = data.iter().position(|&b| b == b',')?;
    let sum = serde_json::from_slice::<u64>(&data[1..i]).ok()?;
    let body = &data[i + 1..data.len() - 1];
    if checksum(body) != sum {
        return None;
    }
    let (n, mut s, mut h) = serde_json::from_slice::<(u64, Save, Hunger)>(body).ok()?;
    // A 1.4 world can have a full rack and a planet half excavated. Upgrade
    // the roster in memory, leaving all leases, cargo and terrain in place.
    if h.colony == 0 {
        let legacy = *[0, 0, 0, 1, 2, 2, 4, 4, 8, 10, 10].get(h.bought as usize)?;
        if s.drones != legacy
            || s.pit.fleet.len() > legacy as usize
            || h.bored != 0
            || h.drilled != 0
            || h.garden.is_some()
        {
            return None;
        }
        s.drones = crate::hunger::drones(h.bought);
        h.colony = 1;
    }
    (n > 0 && h.born && h.valid(&s)).then_some((n, s, h))
}
// One checksum covers both fragments. Stage the overflow first, so an
// interrupted write can only invalidate the *older* of the two snapshots.
// Ordinary saves still use the original single-page 1.4 representation.
fn split(data: Vec<u8>, page: usize) -> (Vec<u8>, Option<Vec<u8>>) {
    if data.len() <= PAGE {
        return (data, None);
    }
    let mut front = vec![b'A' + page as u8];
    let mut rest = vec![b'a' + page as u8];
    front.extend_from_slice(&data[..PAGE - 1]);
    rest.extend_from_slice(&data[PAGE - 1..]);
    (front, Some(rest))
}
fn join(front: &[u8], rest: &[u8], i: usize) -> Option<Vec<u8>> {
    if front.len() != PAGE
        || front[0] != b'A' + i as u8
        || rest.first() != Some(&(b'a' + i as u8))
        || rest.len() > PAGE
    {
        return None;
    }
    Some([&front[1..], &rest[1..]].concat())
}
pub fn load_cove(host: &mut dyn ServerHost) -> Result<(u64, Save, Hunger), ()> {
    let mut found = false;
    let mut best: Option<(u64, Save, Hunger)> = None;
    for (i, slot) in COVE.iter().enumerate() {
        let page = match slot.get_existing(&mut *host, Holder::Level) {
            Ok(Some(data)) => data,
            Ok(None) => continue,
            Err(AttachmentError::Decode) => {
                found = true;
                continue;
            }
            Err(_) => return Err(()),
        };
        found = true;
        let page = if page.first() == Some(&(b'A' + i as u8)) {
            let rest = match TAIL[i].get_existing(&mut *host, Holder::Level) {
                Ok(Some(data)) => data,
                Ok(None) | Err(AttachmentError::Decode) => continue,
                Err(_) => return Err(()),
            };
            let Some(data) = join(&page, &rest, i) else {
                continue;
            };
            data
        } else {
            page
        };
        if let Some(v) = read_cove(&page)
            && v.0 as usize % 2 == i
            && best.as_ref().is_none_or(|b| b.0 < v.0)
        {
            best = Some(v);
        }
    }
    if let Some(v) = best {
        return Ok(v);
    }
    if found {
        return Err(());
    }
    Ok((0, Save::default(), Hunger::new()))
}
pub fn stage_cove(
    host: &mut dyn ServerHost,
    s: &Save,
    h: &Hunger,
    seq: &mut u64,
) -> Result<(), ()> {
    if !h.born {
        return Ok(());
    }
    let n = seq.checked_add(1).ok_or(())?;
    let bytes = pack_cove(s, h, n).ok_or(())?;
    let page = n as usize % 2;
    let (bytes, rest) = split(bytes, page);
    if let Some(rest) = rest {
        TAIL[page]
            .set(&mut *host, Holder::Level, rest)
            .map_err(|_| ())?;
    }
    COVE[page].set(host, Holder::Level, bytes).map_err(|_| ())?;
    *seq = n;
    Ok(())
}

#[test]
fn the_two_fragments_belong_to_the_same_generation() {
    for page in [0, 1] {
        let bytes = vec![39u8; MAX_COVE];
        let (a, b) = split(bytes.clone(), page);
        let b = b.unwrap();
        assert_eq!((a.len(), b.len()), (PAGE, PAGE));
        assert_eq!(join(&a, &b, page).unwrap(), bytes);
        assert!(join(&a, &b, 1 - page).is_none());
        assert!(join(&a, &[], page).is_none());
        assert!(join(&a[..a.len() - 1], &b, page).is_none());
        let (normal, tail) = split(vec![5; PAGE], page);
        assert!(tail.is_none() && normal.len() == PAGE);
    }
}
