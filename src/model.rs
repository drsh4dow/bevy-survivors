use bevy::prelude::*;

pub(crate) const ARENA_HALF_SIZE: f32 = 620.0;
pub(crate) const PLAYER_SPEED: f32 = 310.0;
pub(crate) const PLAYER_RADIUS: f32 = 18.0;
pub(crate) const ENEMY_RADIUS: f32 = 17.0;
pub(crate) const GEM_RADIUS: f32 = 9.0;
pub(crate) const PROJECTILE_RADIUS: f32 = 6.0;
pub(crate) const RUN_SECONDS: f32 = 300.0;
pub(crate) const CONTACT_COOLDOWN: f32 = 0.65;
pub(crate) const PICKUP_RADIUS: f32 = 34.0;
pub(crate) const MAX_ENEMIES: usize = 130;
pub(crate) const MAX_GEMS: usize = 220;
pub(crate) const MAX_PROJECTILES: usize = 90;

#[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Hash, States)]
pub(crate) enum GameState {
    #[default]
    Title,
    Playing,
    Paused,
    LevelUp,
    GameOver,
}

#[derive(Component)]
pub(crate) struct Player;

#[derive(Component)]
pub(crate) struct Enemy {
    pub(crate) speed: f32,
    pub(crate) contact_damage: f32,
    pub(crate) xp_value: u32,
}

#[derive(Component)]
pub(crate) struct Health {
    pub(crate) current: f32,
    pub(crate) max: f32,
}

#[derive(Component)]
pub(crate) struct ContactTimer(pub(crate) Timer);

#[derive(Component)]
pub(crate) struct XpGem {
    pub(crate) value: u32,
}

#[derive(Component)]
pub(crate) struct Projectile {
    pub(crate) velocity: Vec2,
    pub(crate) lifetime: Timer,
    pub(crate) damage: f32,
}

#[derive(Component)]
pub(crate) struct GameplayEntity;

#[derive(Component)]
pub(crate) struct TitleUi;

#[derive(Component)]
pub(crate) struct PauseUi;

#[derive(Component)]
pub(crate) struct LevelUpUi;

#[derive(Component)]
pub(crate) struct GameOverUi;

#[derive(Component)]
pub(crate) struct HudText;

#[derive(Resource)]
pub(crate) struct RunClock {
    pub(crate) elapsed: f32,
}

impl Default for RunClock {
    fn default() -> Self {
        Self { elapsed: 0.0 }
    }
}

#[derive(Resource)]
pub(crate) struct SpawnClock {
    pub(crate) timer: Timer,
    pub(crate) spawn_index: u32,
}

impl Default for SpawnClock {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(1.0, TimerMode::Repeating),
            spawn_index: 0,
        }
    }
}

#[derive(Resource)]
pub(crate) struct AutoWeapon {
    pub(crate) cooldown: Timer,
    pub(crate) damage: f32,
    pub(crate) projectile_speed: f32,
    pub(crate) shots: u32,
}

impl Default for AutoWeapon {
    fn default() -> Self {
        Self {
            cooldown: Timer::from_seconds(0.55, TimerMode::Repeating),
            damage: 18.0,
            projectile_speed: 560.0,
            shots: 1,
        }
    }
}

#[derive(Resource)]
pub(crate) struct Progression {
    pub(crate) level: u32,
    pub(crate) xp: u32,
    pub(crate) next_level_xp: u32,
    pub(crate) enemies_defeated: u32,
}

impl Default for Progression {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            next_level_xp: 8,
            enemies_defeated: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Upgrade {
    Damage,
    FireRate,
    MoveSpeed,
    ExtraShot,
    PickupRange,
}

impl Upgrade {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Damage => "+25% weapon damage",
            Self::FireRate => "+20% fire rate",
            Self::MoveSpeed => "+12% move speed",
            Self::ExtraShot => "+1 projectile per volley",
            Self::PickupRange => "+35% pickup range",
        }
    }
}

#[derive(Resource)]
pub(crate) struct LevelUpChoices {
    pub(crate) choices: [Upgrade; 3],
    pub(crate) move_speed_bonus: f32,
    pub(crate) pickup_bonus: f32,
}

impl Default for LevelUpChoices {
    fn default() -> Self {
        Self {
            choices: [Upgrade::Damage, Upgrade::FireRate, Upgrade::MoveSpeed],
            move_speed_bonus: 1.0,
            pickup_bonus: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_thresholds_grow() {
        let mut progression = Progression::default();
        let first = progression.next_level_xp;
        progression.level += 1;
        progression.next_level_xp += 6 + progression.level * 2;
        assert!(progression.next_level_xp > first);
    }

    #[test]
    fn upgrade_labels_are_not_empty() {
        let upgrades = [
            Upgrade::Damage,
            Upgrade::FireRate,
            Upgrade::MoveSpeed,
            Upgrade::ExtraShot,
            Upgrade::PickupRange,
        ];
        for upgrade in upgrades {
            assert!(!upgrade.label().is_empty());
        }
    }
}
