//! The model of the weapon in the hands: it follows the hunter's steps, breath and turns.

use crate::hunt::{Controls, Hunt};
use crate::weapon::State;
use dh2_preview::held::{Model, Place, Shown};
use dh2_preview::render::{Camera, FOV};
use glam::Vec2;
use std::sync::Arc;

pub struct Held {
    model: Arc<Model>,
    /// Where it is now: it gets everywhere softly.
    at: Option<Place>,
    /// How far up it comes: a scope that isn't looked through stays below the eye.
    most: f32,
    /// How far the eye has gone to the scope, until nothing else shows at 1.
    through: f32,
    /// It lags behind the view.
    lag: Vec2,
    seen: Vec2,
    clock: f32,
}

impl Held {
    pub fn new(model: Arc<Model>) -> Held {
        Held { model, at: None, most: 1.0, through: 0.0, lag: Vec2::ZERO, seen: Vec2::ZERO, clock: 0.0 }
    }

    /// Whether only the view through the scope is left.
    pub fn through(&self) -> bool {
        self.through >= 1.0
    }

    /// How it stands now.
    pub fn step(&mut self, h: &Hunt, view: &Camera, c: &Controls, clock: f32) -> Option<Shown> {
        let dt = (clock - self.clock).clamp(0.0, 0.1);
        self.clock = clock;
        let soft = |rate: f32| 1.0 - (-rate * dt).exp();
        let low = h.gun.kind.scope.is_some() && !c.aim;
        self.most += (if low { 0.35 } else { 1.0 } - self.most) * soft(12.0);
        let go = if h.scoped(c) && self.most > 0.93 { 5.5 } else { -5.5 };
        self.through = (self.through + go * dt).clamp(0.0, 1.0);
        let (sequence, t) = h.gun.moment()?;
        let mut s = self.model.shown(sequence, t, self.most, h.gun.kept())?;

        // A quick turn leaves it behind for a moment.
        let now = Vec2::new(view.yaw, view.pitch);
        let by = now - self.seen;
        self.seen = now;
        let by = Vec2::new(by.x.sin().atan2(by.x.cos()), by.y);
        if by.length() < 0.6 {
            self.lag = (self.lag - by * 0.5).clamp(Vec2::splat(-0.07), Vec2::splat(0.07));
        }
        self.lag *= 1.0 - soft(9.0);
        let steady = if matches!(h.gun.state, State::Ready | State::Cock) && c.aim { 0.15 * (1.0 - self.through) * (1.0 - h.leaning()) } else { 1.0 };

        let (bob, pace) = h.stride();
        let breath = (h.seconds * 1.5).sin();
        let mut at = self.at.unwrap_or(s.gun);
        for i in 0..6 {
            at[i] += (s.gun[i] - at[i]) * if h.gun.state == State::Fire { soft(45.0) } else { soft(22.0) };
        }
        self.at = Some(at);
        at[0] += (bob.sin() * 0.0085 * pace + self.lag.x * -0.06) * steady;
        at[2] += (-(bob * 2.0).cos().abs() * 0.007 * pace + breath * 0.0014) * steady - h.rising() * 0.0002;
        at[3] += (self.lag.y.to_degrees() + breath * 0.18 + (bob * 2.0).sin() * 0.35 * pace) * steady;
        at[4] += bob.sin() * 0.8 * pace * steady;
        at[5] += (self.lag.x.to_degrees() + bob.cos() * 0.4 * pace) * steady;
        if let Some([y, _, wide]) = self.model.weapon.scope {
            // The glass comes up to the eye until it is as large as in the view through the scope.
            let near = wide / ((s.fov.min(FOV) / 2.0).to_radians().tan() * 0.86);
            let part = self.through * self.through * (3.0 - 2.0 * self.through);
            at[1] = (at[1] + (near - y - at[1]) * part).max(near - y);
            s.enlarged = ((view.fov / 2.0).to_radians().tan() / (h.scope_fov() / 2.0).to_radians().tan()).max(1.0);
        }
        s.gun = at;
        // As large as with the usual view, whatever the settings say.
        s.fov = s.fov.min(FOV);
        Some(s)
    }
}
