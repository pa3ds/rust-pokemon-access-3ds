//! Sun's field: where the player is and what stands around them (`reader`), the zones and every
//! area's events out of the player's ROM (`zones`) and the outdoor areas' parts (`parts`), the
//! camera the compass turns by (`camera`, `camera_regions`), and the walls, lattice and mesh P's
//! ways are searched over (`walls`, `lattice`, `navmesh`).

pub mod camera;
pub mod camera_regions;
pub mod lattice;
pub mod navmesh;
pub mod parts;
pub mod plaza;
pub mod props;
pub mod pushing;
pub mod reader;
pub mod walls;
pub mod zones;

pub mod castle;

pub mod ambush;
