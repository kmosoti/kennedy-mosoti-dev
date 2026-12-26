//! How the planet, its servers, the gardener and the duck move, and when they
//! have all come to rest.

use super::{IDLE_SPIN, Planet, RADIUS, Server, VIEW_H, along, polar, wrap};
use crate::pen::{approach, lerp, pick, rnd};
use crate::stage::Tick;
use sim_kernel::gardener::{Mood, Need, Senses};

impl Server {
    fn at_rest(&self) -> bool {
        self.lift == 0.0
            && self.lift_v == 0.0
            && self.lean.abs() < 0.1
            && self.lean_v.abs() < 1.0
            && self.size > 0.99
            && self.joy == 0.0
    }
}

impl Planet {
    pub(super) fn at_rest(&self) -> bool {
        let idle = match self.mind.mood {
            Mood::Nap => true,
            Mood::Wander => self.calm && self.nearest_trouble().is_none(),
            _ => false,
        };
        let d = &self.duck;
        idle && self.drag.is_none()
            && self.spin_v.abs() < 0.05
            && d.v.0.hypot(d.v.1) < 1.0
            && (self.calm || d.turn_v.abs() < 0.01)
            && self.servers.iter().all(Server::at_rest)
    }

    /// Moves everything on by one frame. `half` is half the width in view.
    pub(super) fn advance(&mut self, tick: Tick, half: f64) {
        let idle = if self.calm || !tick.company {
            0.0
        } else {
            IDLE_SPIN
        };
        if self.drag.is_none() {
            let rate = if tick.company { 0.9 } else { 2.2 };
            self.spin_v = lerp(self.spin_v, idle, approach(rate, tick.dt));
            self.spin += self.spin_v * tick.dt;
        }
        self.think(tick);
        self.move_servers(tick.dt, idle);
        self.move_duck(tick, half);
    }

    pub(super) fn cause_trouble(&mut self) {
        let nearby: Vec<_> = (0..self.servers.len())
            .filter(|&i| {
                let s = &self.servers[i];
                s.need.is_none() && (self.seen_at(s.angle) - 3.0).abs() < self.view * 0.75
            })
            .collect();
        if !nearby.is_empty() {
            let s = &mut self.servers[nearby[pick(nearby.len())]];
            s.need = Some(Need::ALL[pick(Need::ALL.len())]);
            s.lean_v = 120.0;
        }
    }

    /// The closest server in view that needs help.
    fn nearest_trouble(&self) -> Option<usize> {
        let away = |i: &usize| wrap(self.servers[*i].angle - self.angle).abs();
        (0..self.servers.len())
            .filter(|&i| {
                let s = &self.servers[i];
                s.need.is_some() && self.seen_at(s.angle).abs() < self.view + 4.0
            })
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Walks towards an angle and says whether it is there yet.
    fn walk(&mut self, to: f64, speed: f64, dt: f64) -> bool {
        let gap = wrap(to - self.angle);
        let most = if self.calm { 360.0 } else { speed * dt };
        let step = gap.clamp(-most, most);
        if gap.abs() > 0.05 {
            self.facing = gap.signum();
            self.stride += step.abs() * 2.3;
        }
        self.angle += step;
        gap.abs() < 0.3
    }

    fn think(&mut self, tick: Tick) {
        let Tick { dt, t, company } = tick;
        let trouble = self.nearest_trouble();
        let mut arrived = false;
        match (self.mind.mood, self.target) {
            (Mood::Wander, _) if !self.calm => {
                let ahead = -self.spin - 2.0 + (t / 2.6).sin() * 5.0;
                self.walk(ahead, 4.2, dt);
            }
            (Mood::Notice, Some(i)) => {
                self.facing = if wrap(self.servers[i].angle - self.angle) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
            }
            (Mood::Hurry, Some(i)) => {
                let s = &self.servers[i];
                let (angle, w) = (s.angle, s.w);
                let side = if wrap(self.angle - angle) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let beside = angle + side * ((w / 2.0 + 52.0) / RADIUS).to_degrees();
                arrived = self.walk(beside, 11.0, dt);
                if arrived {
                    self.facing = -side;
                }
            }
            _ => {}
        }

        // Keep it within reach of the screen, and in plain sight when dizzy.
        let seen = self.seen_at(self.angle);
        let reach = if self.mind.mood == Mood::Dizzy {
            self.view * 0.6
        } else {
            self.view + 6.0
        };
        if seen.abs() > reach {
            self.angle = -self.spin + seen.signum() * reach;
        }

        let senses = Senses {
            trouble: trouble.is_some(),
            target_waiting: self.target.is_some_and(|i| self.servers[i].need.is_some()),
            arrived,
            drifting_off: seen.abs() > self.view * 0.7,
            spinning_fast: self.spin_v.abs() > 38.0,
            settled: self.spin_v.abs() < 14.0,
            alone: !company,
            calm: self.calm,
        };
        if let Some(mood) = self.mind.step((dt * 1000.0).round() as u32, senses) {
            match mood {
                Mood::Notice => self.target = trouble,
                Mood::Celebrate => {
                    if let Some(i) = self.target.take() {
                        let s = &mut self.servers[i];
                        s.need = None;
                        s.joy = 1.0;
                        s.lift_v = -300.0;
                    }
                }
                Mood::Wander | Mood::Nap | Mood::Dizzy => self.target = None,
                Mood::Hurry | Mood::Help => {}
            }
            self.show_mood();
        }

        if company && !self.calm {
            self.next_trouble -= dt;
            if self.next_trouble < 0.0 && self.mind.mood != Mood::Nap {
                self.next_trouble = rnd(7.0, 12.0);
                if trouble.is_none() {
                    self.cause_trouble();
                }
            }
        }
    }

    fn move_servers(&mut self, dt: f64, idle: f64) {
        let sway = (self.spin_v - idle).clamp(-60.0, 60.0) * 0.22;
        for s in &mut self.servers {
            s.size = lerp(s.size, 1.0, approach(6.0, dt));
            s.joy = (s.joy - dt * 0.6).max(0.0);
            if self.calm {
                (s.lift, s.lift_v, s.lean, s.lean_v) = (0.0, 0.0, 0.0, 0.0);
                continue;
            }
            s.lift_v += 1500.0 * dt;
            s.lift += s.lift_v * dt;
            if s.lift > 0.0 {
                s.lift = 0.0;
                s.lift_v = if s.lift_v > 140.0 {
                    -s.lift_v * 0.35
                } else {
                    0.0
                };
            }
            s.lean_v += (-90.0 * (s.lean + sway) - 7.0 * s.lean_v) * dt;
            s.lean = (s.lean + s.lean_v * dt).clamp(-35.0, 35.0);
        }
    }

    fn move_duck(&mut self, tick: Tick, half: f64) {
        let Tick { dt, t, company } = tick;
        if self.drag.as_ref().is_some_and(|d| d.duck) {
            return;
        }
        if self.calm {
            self.duck.v = (0.0, 0.0);
            return;
        }
        let ceiling = VIEW_H - self.window / self.scale + 58.0;
        let d = &mut self.duck;
        d.at = (d.at.0 + d.v.0 * dt, d.at.1 + d.v.1 * dt);
        d.turn += d.turn_v * dt;
        let speed = d.v.0.hypot(d.v.1);
        if !company || speed > 45.0 {
            let drag = (if company { -0.7 } else { -2.0 } * dt).exp();
            d.v = (d.v.0 * drag, d.v.1 * drag);
        } else if speed < 16.0 {
            d.v = (d.v.0 + rnd(-4.0, 4.0), d.v.1 + rnd(-3.0, 3.0));
        }
        // Left to itself, it floats the right way up.
        let (level, rate) = if company {
            ((t * 0.4).sin() * 0.06 - d.turn.sin() * 0.3, 0.8)
        } else {
            (-d.turn.sin() * 2.0, 6.0)
        };
        d.turn_v = lerp(d.turn_v, level, approach(rate, dt));

        let side = (half - 58.0).max(0.0);
        if d.at.0.abs() > side {
            d.at.0 = side.copysign(d.at.0);
            d.v.0 = d.v.0.abs().copysign(-d.at.0);
        }
        if d.at.1 < ceiling {
            d.at.1 = ceiling;
            d.v.1 = d.v.1.abs() * 0.9;
        }
        let (a, height) = polar(d.at);
        if height < 150.0 && speed < 60.0 {
            d.v.1 -= 40.0 * dt;
        }
        if height < 54.0 {
            let (nx, ny) = (a.to_radians().sin(), -a.to_radians().cos());
            let into = d.v.0 * nx + d.v.1 * ny;
            if into < 0.0 {
                d.v = (d.v.0 - 1.8 * into * nx, d.v.1 - 1.8 * into * ny);
            }
            let out = 54.0 - height;
            d.at = (d.at.0 + nx * out, d.at.1 + ny * out);
        }
        if d.v.0.hypot(d.v.1) > 130.0 {
            let spin = self.spin;
            let bumped = self.servers.iter_mut().find(|s| {
                along(wrap(a - s.angle - spin)) < s.w / 2.0 + 44.0 && height < s.h + 46.0
            });
            if let Some(s) = bumped {
                s.lean_v += d.v.0.clamp(-700.0, 700.0) * 0.5;
                s.lift_v = -170.0;
                d.v.1 = -d.v.1.abs() * 0.7 - 70.0;
                self.say("Bonk. The server has filed a report about a duck.");
            }
        }
    }
}
