use crate::app::BG_COLOR;
use ratatui::layout::Rect;
use ratatui::Frame;
use tachyonfx::{fx, Duration, Effect, EffectRenderer, EffectTimer, Interpolation, Motion};

const TICK: Duration = Duration::from_millis(10);

#[derive(Debug)]
pub struct EffectRunner {
    effect_manager: Effect,
}

impl EffectRunner {
    pub fn transition_exit(left: bool) -> Self {
        let motion = Self::motion(left);
        let effect = fx::sweep_out(
            motion,
            10,
            25,
            BG_COLOR,
            Self::timer(),
        );
        Self {
            effect_manager: effect
        }
    }

    pub fn transition_enter(left: bool) -> Self {
        let motion = Self::motion(left);
        let effect = fx::sweep_in(
            motion,
            10,
            25,
            BG_COLOR,
            Self::timer(),
        );
        Self {
            effect_manager: effect
        }
    }

    pub fn is_running(&self) -> bool {
        self.effect_manager.running()
    }

    /// Process the animation, if there is one running
    ///
    /// Returns true if the animation will continue to run, false otherwise
    pub fn process(&mut self, frame: &mut Frame, area: Rect) -> bool {
        if !self.is_running() {
            return false;
        }
        self.effect_manager.set_area(area);
        frame.render_effect(&mut self.effect_manager, area, TICK);
        self.effect_manager.running()
    }

    fn timer() -> EffectTimer {
        (180, Interpolation::Linear).into()
    }

    fn motion(left: bool) -> Motion {
        if left {
            Motion::LeftToRight
        } else {
            Motion::RightToLeft
        }
    }
}
