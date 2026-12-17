//! Tiny CPU inference for the 32 ParticleGAN models. The sandbox receives no
//! training runtime, files, network, or executable model code. All design
//! decisions are mapped to finite game actions by the simulation.
use std::sync::OnceLock;

const H: usize = 32;
const ROWS: usize = 1536;
const BYTES: usize = 8 + 4 * (ROWS * 2 + H * 2 + H + H * H + H + 2 * H + 2);
struct Generator {
    table: Vec<[f32; 2]>,
    layer1: Vec<[f32; 2]>,
    bias1: [f32; H],
    layer2: Vec<[f32; H]>,
    bias2: [f32; H],
    output: [[f32; H]; 2],
    bias3: [f32; 2],
    // Populate these from the network in this instance. Stable particles are
    // shared across frames, even when there are hundreds of blocks in flight.
    points: Vec<OnceLock<[f32; 2]>>,
    contexts: OnceLock<[Vec<u16>; 4]>,
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn row<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| {
            let (float, rest) = self.0.split_at(4);
            self.0 = rest;
            f32::from_le_bytes(float.try_into().unwrap())
        })
    }
    fn matrix<const N: usize>(&mut self, n: usize) -> Vec<[f32; N]> {
        (0..n).map(|_| self.row()).collect()
    }
}

impl Generator {
    fn read(bytes: &[u8; BYTES]) -> Self {
        assert_eq!(&bytes[..4], b"PGN1");
        assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]) as usize, H);
        assert_eq!(u16::from_le_bytes([bytes[6], bytes[7]]) as usize, ROWS);
        let mut r = Reader(&bytes[8..]);
        let model = Self {
            table: r.matrix(ROWS),
            layer1: r.matrix(H),
            bias1: r.row(),
            layer2: r.matrix(H),
            bias2: r.row(),
            output: [r.row(), r.row()],
            bias3: r.row(),
            points: (0..ROWS).map(|_| OnceLock::new()).collect(),
            contexts: OnceLock::new(),
        };
        assert!(r.0.is_empty());
        model
    }
    fn eval(&self, idx: usize) -> [f32; 2] {
        fn dense<const N: usize, const M: usize>(
            x: &[f32; N],
            w: &[[f32; N]],
            mut b: [f32; M],
            hidden: bool,
        ) -> [f32; M] {
            for (i, y) in b.iter_mut().enumerate() {
                for (weight, v) in w[i].iter().zip(x) {
                    *y += weight * v;
                }
                if hidden && *y < 0.0 {
                    *y *= 0.2;
                }
            }
            b
        }
        let a = dense(&self.table[idx], &self.layer1, self.bias1, true);
        let b = dense(&a, &self.layer2, self.bias2, true);
        dense(&b, &self.output, self.bias3, false)
    }
    fn point(&self, i: usize) -> [f32; 2] {
        *self.points[i].get_or_init(|| self.eval(i).map(|x| x.clamp(-1.15, 1.15)))
    }
    fn bins(&self) -> &[Vec<u16>; 4] {
        self.contexts.get_or_init(|| {
            let mut out: [Vec<u16>; 4] = Default::default();
            for row in 0..ROWS {
                out[group(self.point(row)[0])].push(row as u16);
            }
            out
        })
    }
}

/// Stable, domain-separated row selection. No dependency on machine time or
/// frame rate. Rendering never consumes a random number from the economy.
pub fn hash(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

macro_rules! models {
    ($($variant:ident => $name:literal),*) => {
        #[derive(Clone,Copy,Debug)]
        pub enum Net { $($variant),* }
        impl Net {
            fn weights(self)->&'static Generator {
                match self {
                    $(Self::$variant=>{
                        static MODEL:OnceLock<Generator>=OnceLock::new();
                        MODEL.get_or_init(||Generator::read(include_bytes!(concat!("../models/",$name,".pgn"))))
                    }),*
                }
            }
        }
        #[cfg(test)]
        #[test]
        fn all_generators_match_pytorch(){
            let refs=std::env::var_os("SW_REFERENCE").map(std::path::PathBuf::from);
            let mut checked=0;
            let mut worst=0.0f32;
            $(
                let record:serde_json::Value=serde_json::from_str(include_str!(concat!("../models/",$name,".json"))).unwrap();
                let net=Net::$variant.weights();
                for (i,row) in [0,17,322,910,1535].iter().enumerate() {
                    let got=net.eval(*row);
                    for j in 0..2 {
                        let expected=record["reference"][i][j].as_f64().unwrap() as f32;
                        assert!((got[j]-expected).abs()<1e-4,"{} {:?} {}",$name,got,expected);
                    }
                }
                assert!(record["mean_prior_change"].as_f64().unwrap()>0.);
                assert!(record["w1"].as_f64().unwrap()<0.12);
                assert!((0..ROWS).all(|i|net.eval(i).iter().all(|v|v.is_finite())));
                // Optional independent all-row check. The references stay
                // in target and are never used by or packaged with the game.
                if let Some(dir)=&refs {
                    let raw=std::fs::read(dir.join(concat!($name,".f32"))).unwrap();
                    assert_eq!(raw.len(), ROWS*8);
                    for (i,v) in raw.chunks_exact(8).enumerate() {
                        let expected = [0,4].map(|k|f32::from_le_bytes(v[k..k+4].try_into().unwrap()));
                        let got=net.eval(i);
                        for j in 0..2 {
                            let error=(got[j]-expected[j]).abs();
                            assert!(error<1e-5, "{} row {}, axis {}: {}",$name,i,j,error);
                            worst=worst.max(error);
                        }
                        checked+=1;
                    }
                }
            )*
            if refs.is_some() {
                assert_eq!(checked,32*ROWS);
                println!("Checked {checked} Rust output pairs against NumPy, max component error {worst:.9}");
            }
        }
    }
}
models!(Geode=>"geode", Charter=>"charter", Weather=>"weather", Chord=>"chord",
    Vortex=>"vortex", Lattice=>"lattice", Aurora=>"aurora", Appetite=>"appetite",
    Instinct=>"instinct", Tendril=>"tendril", Gaze=>"gaze", Resonance=>"resonance",
    Reflex=>"reflex", Dentition=>"dentition", Pulse=>"pulse", Roots=>"roots",
    Rapture=>"rapture", Bloom=>"bloom", Vein=>"vein", Prospector=>"prospector",
    Writhe=>"writhe", Approval=>"approval", Nursery=>"nursery", Rift=>"rift",
    Reach=>"reach", Grip=>"grip", Pull=>"pull", Forage=>"forage",
    Fracture=>"fracture", Swarm=>"swarm", Gullet=>"gullet", Eclipse=>"eclipse");

pub fn group(x: f32) -> usize {
    ((x * 1.6666666 + 2.) as usize).min(3)
}

impl Net {
    fn index(self, key: u64) -> u64 {
        hash(key ^ ((self as u64 + 1) << 54))
    }
    pub fn draw(self, key: u64) -> [f32; 2] {
        self.weights()
            .point((self.index(key) % ROWS as u64) as usize)
    }
    /// Walk the learned prior without replacement for a cloud or surface.
    /// 1536 is made up of powers of two and three. This stride skips neither.
    pub fn series(self, seed: u64, i: usize) -> [f64; 2] {
        // Reduce in u64 before converting to a wasm32 pointer width. A
        // native test run and the playable module must pick the same vein.
        let n = (self.index(seed) % ROWS as u64) as usize;
        self.weights()
            .point((n + 541 * (i % ROWS)) % ROWS)
            .map(f64::from)
    }
    /// Draw uniformly from every particle with the requested context. There
    /// is no retry limit or fallback to a neighbouring context.
    pub fn respond(self, context: usize, key: u64) -> usize {
        group(self.condition(context, key))
    }
    pub fn condition(self, context: usize, key: u64) -> f32 {
        let net = self.weights();
        let clan = &net.bins()[context.min(3)];
        let row = clan[(self.index(key) % clan.len() as u64) as usize];
        net.point(row as usize)[1]
    }
    pub fn strength(self, context: usize, key: u64) -> f64 {
        ((self.condition(context, key) as f64 + 1.) * 0.5).clamp(0., 1.)
    }
}

#[cfg(test)]
#[test]
fn series_are_full_cycles_starting_at_the_drawn_particle() {
    for net in [Net::Vein, Net::Swarm, Net::Nursery, Net::Rift] {
        for key in [0, 1, u64::MAX] {
            assert_eq!(net.series(key, 0), net.draw(key).map(f64::from));
            assert_eq!(net.series(key, ROWS), net.series(key, 0));
            let mut used = [false; ROWS];
            for i in 0..ROWS {
                let ix = ((net.index(key) % ROWS as u64 + 541 * i as u64) % ROWS as u64) as usize;
                assert_eq!(net.series(key, i), net.weights().point(ix).map(f64::from));
                assert!(!std::mem::replace(&mut used[ix], true));
            }
        }
    }
}

#[cfg(test)]
#[test]
fn conditional_indices_cover_the_full_latent_prior() {
    for n in [
        Net::Appetite,
        Net::Instinct,
        Net::Reflex,
        Net::Rapture,
        Net::Prospector,
        Net::Approval,
        Net::Reach,
        Net::Pull,
        Net::Forage,
    ] {
        let model = n.weights();
        let mut visited = [false; ROWS];
        for (i, rows) in model.bins().iter().enumerate() {
            assert!(rows.len() > 256, "{n:?} {i}");
            for &r in rows {
                assert!(!visited[r as usize]);
                visited[r as usize] = true;
                assert_eq!(group(model.eval(r as usize)[0]), i);
            }
        }
        assert!(visited.into_iter().all(|b| b));
    }
}

#[cfg(test)]
#[test]
fn pip_responds_to_context_without_becoming_predictable() {
    for net in [Net::Appetite, Net::Instinct, Net::Reflex] {
        let mut matches = 0;
        let mut kinds = [false; 4];
        for key in 0..400 {
            let context = (key % 4) as usize;
            let response = net.respond(context, key);
            kinds[response] = true;
            matches += i32::from(response == context);
        }
        assert!(kinds.iter().all(|x| *x));
        assert!((135..395).contains(&matches), "{net:?}: {matches}");
    }
}
