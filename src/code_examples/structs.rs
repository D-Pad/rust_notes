use std::{thread, time::Duration, io::Write};
use crate::traits::{
    BasicAbilities, 
};


enum Class {
    Mage,
    Warrior
}


// Character types 
struct CharacterStats {
    attack: u32,
    health: u32,
    max_health: u32
}

impl CharacterStats {
    
    fn new(attack: u32, health: u32) -> Self {
        Self { attack, health, max_health: health } 
    }
    
    fn is_alive(&self) -> bool {
        self.health > 0
    }

    fn receive_damage(&mut self, incoming_damage: u32) {
        self.health = std::cmp::max(self.health - incoming_damage, 0); 
    }

}


// --------------------- Character classes and types ----------------------- //
struct Player {
    stats: CharacterStats,
    class: Class, 

    // Player-only fields
    gold: u32,
    experience: u32,
}

impl Player {
   
    fn new(class: Class) -> Self {
        Self { 
            stats: CharacterStats::new(5, 100),
            class,
            gold: 10,
            experience: 0
        }
    }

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

// ----------------------------- Demo function ----------------------------- //
const INTRO_TEXT: &'static str = r#"
You enter a cave and are ambushed by 2 enemies.
"#;



pub fn run() {

    const NANO_SEC_DELAY: u32 = 50000000;
    let mut user_input: String = String::new(); 

    print!("Choose your class:\n  1. Warrior\n  2. Mage\n");
    if let Err(e) = std::io::stdin().read_line(&mut user_input) {
        println!("Failed to parse input: {e}");
        return;
    };

    let class: Class = match user_input.trim().parse() {
        Ok(v) => {
            match v {
                1 => Class::Warrior,
                2 => Class::Mage,
                _ => { 
                    println!("Invalid option: {v}");
                    return 
                }
            }
        },
        Err(_) => { println!("Failed to parse input"); return; }
    };

    // Initialize players and enemies
    let mut player = Player::new(class);

    let mut enemy: Enemy = Enemy { stats: CharacterStats::new(2, 50) };

    // Intro message
    print!("\x1b[36m");
    for ch in INTRO_TEXT.chars() {
        print!("{ch}");
        if let Err(e) = std::io::stdout().flush() {
            println!("\nFailed to flush buffer: {e}");
            return;
        };
        thread::sleep(Duration::new(0, NANO_SEC_DELAY));
    }
    print!("\x1b[0m");

    loop {

        // Player turn 
        if !player.stats.is_alive() {
            println!("You lose"); 
            break;
        }

        if !enemy.stats.is_alive() {
            println!("You win");
            break;
        }

        println!("Choose action:\n  1. Attack\n  2. Defend");
        
        user_input = String::new();
        if let Err(_) = std::io::stdin().read_line(&mut user_input) {
            println!("Failed to read user input");
            break;
        };

        let user_choice: u8 = match user_input.trim().parse() {
            Ok(v) => v,
            Err(_) => { println!("Invalid input"); return }
        };

        if user_choice == 1 {
            enemy.stats.receive_damage(player.attack());
            player.stats.receive_damage(enemy.attack());
        }

        else if user_choice == 2 {
            player.stats.receive_damage(player.defend(enemy.attack()));
        }

        println!(
            "You:\n  HP: {}\nEnemy:\n  HP: {}",
            player.stats.health,
            enemy.stats.health
        );

    }

    enemy.defend(player.attack());
    player.add_gold(2);
    player.spend_gold(1);
    player.add_experience(200);

}

