//! Game entities: player, projectiles, enemies, pickups and bosses (PRD 7.2).

pub mod boss;
pub mod bullet;
pub mod enemy;
pub mod enemy_bullet;
pub mod obstacle;
pub mod pickup;
pub mod player;

pub use boss::Boss;
pub use bullet::Bullet;
pub use enemy::Enemy;
pub use enemy_bullet::EnemyBullet;
pub use pickup::{Pickup, PickupKind};
pub use player::Player;
