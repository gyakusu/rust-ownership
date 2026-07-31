use nalgebra::Vector2;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq)]
struct RigidBodyCore {
    mass: f64,
    radius: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBodyState {
    position: Vector2<f64>,
    velocity: Vector2<f64>,
}

impl RigidBodyState {
    pub fn new(position: Vector2<f64>, velocity: Vector2<f64>) -> Self {
        Self { position, velocity }
    }
}

#[derive(Debug, Clone)]
pub struct RigidBody {
    core: Rc<RigidBodyCore>,
    state: RigidBodyState,
}

impl PartialEq for RigidBody {
    fn eq(&self, other: &Self) -> bool {
        self.core == other.core && self.state == other.state
    }
}

impl RigidBody {
    pub fn new(rho: f64, radius: f64, position: Vector2<f64>, velocity: Vector2<f64>) -> Self {
        let mass = rho * radius * radius * std::f64::consts::PI;

        Self {
            core: Rc::new(RigidBodyCore { mass, radius }),
            state: RigidBodyState::new(position, velocity),
        }
    }

    pub fn mass(&self) -> f64 {
        self.core.mass
    }

    pub fn radius(&self) -> f64 {
        self.core.radius
    }

    pub fn position(&self) -> Vector2<f64> {
        self.state.position
    }

    pub fn velocity(&self) -> Vector2<f64> {
        self.state.velocity
    }

    pub fn with_position(&self, position: Vector2<f64>) -> Self {
        Self {
            core: Rc::clone(&self.core),
            state: RigidBodyState {
                position,
                ..self.state
            },
        }
    }

    pub fn with_velocity(&self, velocity: Vector2<f64>) -> Self {
        Self {
            core: Rc::clone(&self.core),
            state: RigidBodyState {
                velocity,
                ..self.state
            },
        }
    }

    pub fn advance(&self, dt: f64) -> Self {
        let p = self.state.position;
        let v = self.state.velocity;

        Self {
            core: Rc::clone(&self.core),
            state: RigidBodyState {
                position: p + v * dt,
                velocity: v,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::Vector2;

    fn sample_body() -> RigidBody {
        RigidBody::new(2.0, 3.0, Vector2::new(1.0, 2.0), Vector2::new(4.0, 5.0))
    }

    #[test]
    fn new_initializes_fields() {
        let body = sample_body();

        let expected_mass = 2.0 * 3.0 * 3.0 * std::f64::consts::PI;

        assert_eq!(body.mass(), expected_mass);
        assert_eq!(body.radius(), 3.0);
        assert_eq!(body.position(), Vector2::new(1.0, 2.0));
        assert_eq!(body.velocity(), Vector2::new(4.0, 5.0));
    }

    #[test]
    fn with_position_changes_only_position() {
        let body = sample_body();

        let body2 = body.with_position(Vector2::new(10.0, 20.0));

        // 元は変更されない
        assert_eq!(body.position(), Vector2::new(1.0, 2.0));

        // 新しい値
        assert_eq!(body2.position(), Vector2::new(10.0, 20.0));

        // その他は同じ
        assert_eq!(body2.velocity(), body.velocity());
        assert_eq!(body2.mass(), body.mass());
        assert_eq!(body2.radius(), body.radius());

        // Core は共有される
        assert!(Rc::ptr_eq(&body.core, &body2.core));
    }

    #[test]
    fn with_velocity_changes_only_velocity() {
        let body = sample_body();

        let body2 = body.with_velocity(Vector2::new(-1.0, -2.0));

        assert_eq!(body.velocity(), Vector2::new(4.0, 5.0));

        assert_eq!(body2.velocity(), Vector2::new(-1.0, -2.0));
        assert_eq!(body2.position(), body.position());

        assert!(Rc::ptr_eq(&body.core, &body2.core));
    }

    #[test]
    fn advance_moves_position() {
        let body = sample_body();

        let body2 = body.advance(0.5);

        let expected = Vector2::new(1.0, 2.0) + Vector2::new(4.0, 5.0) * 0.5;

        assert_eq!(body2.position(), expected);
        assert_eq!(body2.velocity(), body.velocity());

        // 元は不変
        assert_eq!(body.position(), Vector2::new(1.0, 2.0));

        assert!(Rc::ptr_eq(&body.core, &body2.core));
    }

    #[test]
    fn clone_shares_core() {
        let body = sample_body();
        let cloned = body.clone();

        assert!(Rc::ptr_eq(&body.core, &cloned.core));
        assert_eq!(body, cloned);
    }

    #[test]
    fn partial_eq_works() {
        let body1 = sample_body();
        let body2 = body1.clone();

        assert_eq!(body1, body2);

        let body3 = body1.with_position(Vector2::new(100.0, 200.0));

        assert_ne!(body1, body3);

        let body4 = body1.with_velocity(Vector2::new(0.0, 0.0));

        assert_ne!(body1, body4);
    }

    #[test]
    fn multiple_updates_keep_core_shared() {
        let body = sample_body();

        let body2 = body
            .with_position(Vector2::new(3.0, 4.0))
            .with_velocity(Vector2::new(5.0, 6.0))
            .advance(2.0);

        assert!(Rc::ptr_eq(&body.core, &body2.core));
    }
}
