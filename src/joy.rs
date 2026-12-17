//! A meal, invention or machine purchase provokes a whole-body response.
//! Rapture maps the trigger to one continuous strength. A single draw then
//! drives motor timing, reward, follow-up sound and the number of aftershocks.
use crate::{
    economy::{Game, Sound},
    nets::{Net, hash},
};
use std::f64::consts::PI;

#[derive(Copy, Clone, Default)]
pub struct Joy {
    pub left: u16,
    pub duration: u16,
    pub level: f64,
    pub kind: u8,
    pub echoes: u8,
    pub prize: u16,
}
#[derive(Copy, Clone, Default)]
pub struct Motion {
    pub smile: f64,
    pub squeeze: f64,
    pub expansion: f64,
    pub shake: f64,
    pub roll: f64,
    pub time: f64,
    pub height: f64,
}
impl Joy {
    pub fn new(kind: u8, key: u64) -> Self {
        let strength = Net::Rapture.condition(kind as usize, key) as f64;
        let level = ((strength + 1.) * 0.5).clamp(0., 1.);
        let duration = (55. + level * 46.) as u16 + kind as u16 * 9;
        let echoes = 1 + (level * 3.1) as u8;
        Joy {
            left: duration,
            duration,
            kind,
            level,
            echoes,
            prize: 1u16 << echoes.min(3),
        }
    }
    pub fn catchable(&self) -> bool {
        self.prize > 0 && self.left > 0 && self.left + 7 <= self.duration
    }
    pub fn motion(&self, delta: f64) -> Motion {
        if self.left == 0 {
            return Motion::default();
        }
        let secs = ((self.duration - self.left) as f64 + delta) / 20.;
        let time = secs * 20. / self.duration as f64;
        let ease = |t: f64| {
            let v = t.clamp(0., 1.);
            v * v * (3. - 2. * v)
        };
        let pulse = |c: f64, w: f64| (1. - ((secs - c) / w).abs()).clamp(0., 1.).powi(2);
        let smile = ease(secs / 0.30) * ease((1. - time) / 0.32);
        let squeeze = (PI * (secs / 0.64).min(1.)).sin().max(0.);
        let mut bloom = 0.;
        for i in 0..self.echoes {
            let hit = 0.85 + i as f64 * (0.88 - 0.19 * self.level);
            bloom += pulse(hit, 0.52) * (1. - 0.115 * i as f64);
        }
        // First tuck under the mask, then rise in an uneven series of
        // heaves. Keep the camera and UI completely still.
        let expansion = bloom * (0.68 + 0.40 * self.level);
        let shake = smile * (secs * (13.5 + self.level * 6.)).sin() * (0.40 + 0.60 * bloom);
        Motion {
            smile,
            squeeze,
            expansion,
            shake,
            roll: smile * (secs * 3.8).sin(),
            time,
            height: ((secs * 2.9).sin() * 0.19 + 0.72) * smile + 0.18 * expansion,
        }
    }
}
impl Game {
    // A full drill cannot store a partial heart. Sell the whole reward
    // at the base strike value, with the same preview as the actual payout.
    pub fn heart_sale(&self) -> Option<u128> {
        (self.s.bonus.saturating_add(self.joy.prize) > 60)
            .then(|| self.s.unit() * self.joy.prize as u128)
    }

    pub fn delight(&mut self, kind: u8) {
        let key = hash(
            self.s.appearance
                ^ self.s.feeds.rotate_left(15)
                ^ self.s.active_ticks
                ^ (self.s.exponent() as u64).rotate_left(39),
        );
        self.joy = Joy::new(kind, key);
        if self.s.below.core == 2 {
            self.joy.prize *= 2;
            self.joy.echoes += 1;
            self.joy.duration += 17;
            self.joy.left = self.joy.duration;
        }
    }
    pub fn joy_tick(&mut self) {
        let j = &mut self.joy;
        if j.left == 0 {
            return;
        }
        j.left -= 1;
        let at = j.duration - j.left;
        if (0..j.echoes).any(|n| at == 16 + (n as f64 * (17.6 - 3.8 * j.level)).round() as u16) {
            self.sound = Sound::Purr;
        }
    }
}
