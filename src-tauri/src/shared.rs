//! The one place the gesture engine lives. The event tap, the trackpad
//! callback and the UI all reach it from their own threads.

use crate::macos::tap;
use crate::worker::Job;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;
use trackpad_core::{Config, Effect, Engine, PointerVerdict, Touch};

pub struct Shared {
    engine: Mutex<Engine>,
    jobs: Mutex<Sender<Job>>,
    started: Instant,
}

static SHARED: OnceLock<Shared> = OnceLock::new();

impl Shared {
    pub fn init(config: Config, jobs: Sender<Job>) -> &'static Shared {
        SHARED.get_or_init(|| Shared {
            engine: Mutex::new(Engine::new(config)),
            jobs: Mutex::new(jobs),
            started: Instant::now(),
        })
    }

    pub fn get() -> Option<&'static Shared> {
        SHARED.get()
    }

    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    fn engine(&self) -> MutexGuard<'_, Engine> {
        self.engine.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn send(&self, job: Job) {
        let _ = self.jobs.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).send(job);
    }

    /// Runs a step of the engine, then passes on what it asks for. The engine
    /// stays locked while sending, so effects arrive in order.
    fn step(&self, pad: Option<u64>, run: impl FnOnce(&mut Engine) -> Vec<Effect>) {
        let mut engine = self.engine();
        let effects = run(&mut engine);
        tap::hold_pointer(engine.holds_pointer());
        let trying = engine.is_trying();
        for effect in effects {
            self.send(Job::Effect { pad, effect, trying });
        }
    }

    pub fn touches(&self, pad: u64, aspect: f32, touches: &[Touch]) {
        let now = self.now();
        self.step(Some(pad), |engine| {
            let effects = engine.touches(pad, aspect, touches, now);
            if engine.is_trying() {
                self.send(Job::Fingers(engine.fingers(pad, aspect, touches)));
            }
            effects
        });
    }

    pub fn reset_touches(&self) {
        self.step(None, Engine::reset_touches);
    }

    /// The modifier keys changed. `front` finds the app in front, and is only
    /// asked when it matters.
    pub fn modifiers(&self, flags: u64, front: impl FnOnce() -> Option<String>) {
        self.step(None, |engine| {
            let held = trackpad_core::hold::is_held(&engine.config().hold_keys, flags);
            match (held, engine.is_armed()) {
                (true, false) => engine.arm(front().as_deref()),
                (false, true) => engine.disarm(),
                _ => vec![],
            }
        });
    }

    pub fn disarm(&self) {
        self.step(None, Engine::disarm);
    }

    pub fn mouse_down(&self) -> PointerVerdict {
        let mut engine = self.engine();
        let verdict = engine.mouse_down(self.now());
        tap::hold_pointer(engine.holds_pointer());
        verdict
    }

    pub fn mouse_up(&self) -> PointerVerdict {
        self.engine().mouse_up()
    }

    pub fn holds_pointer(&self) -> bool {
        self.engine().holds_pointer()
    }

    pub fn config(&self) -> Config {
        self.engine().config().clone()
    }

    pub fn set_config(&self, config: Config) {
        self.engine().set_config(config);
    }

    /// Starts or stops trying out a layout. A gesture under way ends first, so
    /// it isn't half pretend and half real.
    pub fn set_trying(&self, layout_id: Option<String>) {
        self.disarm();
        self.engine().set_trying(layout_id);
    }

    pub fn set_teaching(&self, teaching: bool) {
        self.engine().set_teaching(teaching);
    }
}
