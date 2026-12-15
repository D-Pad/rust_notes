

enum AiType {
    Aggressive,
    Docile
}

enum WeaponType {
    Sword,
    Spear,
    Staff,
    Wand
}

struct Weapon {
    base_damage: u32,
    weight: u32,
    weapon_type: WeaponType
}

enum Item {
    Weapon(Weapon),
    Gold(u8)
}


struct CharacterStats {
    health: i32,
    max_health: i32,
    attack: i32,
}

struct Player {
    stats: CharacterStats,
    
    // Player-only fields
    inventory: Vec<Item>,
    experience: u32,
}

struct Enemy<const N: usize> {
    stats: CharacterStats,
    
    // Enemy-only fields
    ai_type: AiType,
    droppable_loot: Vec<Item>,
}

struct Npc {
    stats: CharacterStats,
    
    // NPC-only
    dialogue: String,
    is_unkillable: bool,
}


pub fn run() {

}

