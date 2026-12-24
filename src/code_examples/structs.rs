
use crate::code_examples::traits::{
    BasicAbilities, 
};


// Character types 
struct CharacterStats {
    attack: u32,
}

struct Player {
    stats: CharacterStats,
    
    // Player-only fields
    gold: u32,
    experience: u32,
}

impl Player {
    
    fn add_gold(&mut self, amount: u32) {
        self.gold += amount; 
    }

    fn spend_gold(&mut self, amount: u32) {
        self.gold -= amount;
    }

    fn add_experience(&mut self, amount: u32) {
        self.experience += amount;
    }

}

struct Enemy {
    stats: CharacterStats,
    
    // Enemy-only fields
}

impl BasicAbilities for Player {
    fn attack(&self) -> u32 {
        self.stats.attack
    }
    fn defend(&self, incoming_damage: u32) -> u32 {
        incoming_damage / 2     
    }
}

impl BasicAbilities for Enemy {
    fn attack(&self) -> u32 {
        self.stats.attack
    }
    fn defend(&self, incoming_damage: u32) -> u32 {
        incoming_damage / 2     
    }
}

pub fn run() {

    let mut player = Player {
        stats: CharacterStats {
            attack: 5,
        },
        gold: 10,
        experience: 0
    };

    let enemies: [Enemy;2] = [
        Enemy {
            stats: CharacterStats { 
                attack: 3, 
            },
        },
        Enemy {
            stats: CharacterStats { 
                attack: 4, 
            },
        }
    ];

    // Game loop
    enemies[0].defend(player.attack());
    player.add_gold(2);
    player.spend_gold(1);
    player.add_experience(200);

}

