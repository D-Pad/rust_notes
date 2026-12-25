use std::time::{Instant, Duration};


// Helper functions 
/// # Integer to Binary String Conversion
/// For debugging purposes only.
/// 
/// ## Parameters
///  - **int**: Returns a string of binary characters.
fn int_to_binary_str(
        int: u8, 
        on_ansi_code: Option<&'static str>,
        off_ansi_code: Option<&'static str>,
    ) -> String {
    
    let mut bin_str: String = String::new();
    let mut x: u8 = int;

    let on_col_code: String = String::from(match on_ansi_code {
        Some(c) => c,
        None => ""
    });
    
    let off_col_code: String = String::from(match off_ansi_code {
        Some(c) => c,
        None => ""
    });

    for i in (0..8).rev() {
        
        let y = 2_u8.pow(i);
        
        if x >= y {
            x -= y;
            bin_str.push_str(&format!("{on_col_code}1\x1b[0m"));
        }
        else {
            bin_str.push_str(&format!("{off_col_code}0\x1b[0m"));
        }
   
    }

    bin_str 
}

/// # Boolean From Byte Key
/// This was my best attempt at a manual implementation without bitwise
/// operations. Takes in a `u8` value, and an index to return a boolean value 
/// from a specific bit.
fn bool_from_byte(key: u8, index: usize) -> Option<bool> {
    
    if index > 7 {
        return None;
    }
    
    let shifted_index: usize = (7_i8 - (index as i8)).abs() as usize;
    let mut remainder: u8 = key;
    let mut bit_val: bool = false;

    for i in (shifted_index..8).rev() {

        let x: u8 = 2_u8.pow(i as u32);
        
        if remainder >= x {
            bit_val = true;
            remainder -= x;
        }
        else {
            bit_val = false;
        }
        
        if i == shifted_index {
            break;
        }
        
    };
    
    Some(bit_val)
    
}


/// Index 0 is the most significant bit, matching your version.
struct BoolMask {
    key: u8
}

impl BoolMask {

    fn new(key: u8) -> Self {
        Self { key }
    }

    fn get_bit(&self, index: usize) -> Option<bool> {
        if index > 7 {
            return None;
        }
        let mask = 0b1000_0000u8 >> index;
        Some(self.key & mask != 0)
    }
   
    fn set_key(&mut self, key: u8) {
        self.key = key;
    }

    fn get_key(&self) -> u8 {
        self.key 
    }

    fn set_bit(&mut self, index: usize, value: bool) {
        assert!(index < 8);
        let mask = 0b1000_0000u8 >> index;
        if value {
            self.key |= mask;   // Turn the bit on
        } else {
            self.key &= !mask;  // Turn the bit off
        }
    }

}


fn simple_bitwise_functions() {

    fn dye(int: u8) -> String {
        let on_col = Some("\x1b[1;32m");
        let off_col = Some("\x1b[1;31m");
        int_to_binary_str(int, on_col, off_col)         
    }

    fn show(x: u8, y: u8) {
        let x_str: String = dye(x);
        let y_str: String = dye(y);
        println!("  ({x}) {x_str} -> {y_str} ({y})");
    }
  
    // Bit shifting with >> or <<
    let mut x: u8 = 1;
    println!("\n\x1b[1;4;36mSet x to {x} \x1b[0m({})", dye(x));
    println!("\x1b[33mShift {x} left (<<) by 1 bit:\x1b[0m");
    let mut y: u8 = x << 1;
    show(x, y);

    println!("\x1b[33mShift {x} left (<<) by 2 bits:\x1b[0m");
    y = x << 2;
    show(x, y);

    println!("\x1b[33mShift {x} left (<<) by 3 bits:\x1b[0m");
    y = x << 3; 
    show(x, y);

    x = 240;
    println!("\n\x1b[1;4;36mSet x to {x} \x1b[0m({})", dye(x));
    println!("\x1b[33mShift {x} right (>>) by 1 bit:\x1b[0m");
    y = x >> 1;
    show(x, y);

    println!("\x1b[33mShift {x} right (>>) by 4 bits:\x1b[0m");
    y = x >> 4;
    show(x, y);
    
    println!("\x1b[33mInvert {x} with (!) then shift left (<<) 1 bit:\x1b[0m");
    y = !x << 1;
    show(x, y);

    // Bitwise AND and NOT operations 
    x = 170; 
    println!("\n\x1b[1;4;36mSet x to {x} \x1b[0m({})", dye(x));
    println!("\x1b[33mInvert {x} with (!):\x1b[0m");
    y = !x;  // Not
    show(x, y);

    x = 65;
    y = 33;
    let mut z = x & y; // AND
    println!("\n\x1b[1;4;36mSet x to {x} \x1b[0m({})", dye(x));
    println!("\n    {}\nAND {}\n------------\n  = {}", dye(x), dye(y), dye(z));

    x = 0b00110010;
    y = 0b11111101;
    z = x & y; // AND
    println!("\n\x1b[1;4;36mSet x to {x}  \x1b[0m({})", dye(x));
    println!("\x1b[1;4;36mSet y to {y} \x1b[0m({})", dye(y));
    println!("\n    {}\nAND {}\n------------\n  = {}", dye(x), dye(y), dye(z));
    z = x | y; // OR
    println!("\n    {}\nOR  {}\n------------\n  = {}", dye(x), dye(y), dye(z));
    z = !x; // NOT 
    println!("\nNOT {}\n------------\n  = {}", dye(x), dye(z));

}


pub fn run() { 
   
    println!("\x1b[1;36mBoolean Mask from u8 examples:\x1b[0m");
    let mut bool_str = String::new();
    let mut start: Instant;
    let mut run_time: Duration;
    let mut bool_mask = BoolMask::new(0); 

    fn bit_to_char(bit: bool) -> char {
        if bit { 'T' } else { 'F' }
    }

    for byte_key in [128_u8, 254_u8, 3_u8, 170_u8] {

        // Calculate binary string from input value
        println!("\n\x1b[1;33m ------ BIT MAP KEY: {byte_key} ------\x1b[0m");
        let bin_str = int_to_binary_str(byte_key, Some("\x1b[1;36m"), None);
     
        // Run manual implementation (slow)
        bool_str.clear();
        start = Instant::now(); 
        for i in 0..8 {
            if let Some(bit) = bool_from_byte(byte_key, i) {
                bool_str.push(bit_to_char(bit));
            };
        }
        run_time = start.elapsed(); 
        
        println!("\x1b[1;32m  Manual implementation\x1b[0m: {run_time:?}");
        println!("  +----------+----------+");
        println!("  | binary   | bool     |\n  +----------+----------+"); 
        println!("  | {} | {} |\n  +----------+----------+", bin_str, bool_str);

        // Run bitwise operations (faster)
        bool_str.clear();
        start = Instant::now(); 
        bool_mask.set_key(byte_key); 
        for i in 0..8 {
            if let Some(bit) = bool_mask.get_bit(i as usize) {
                bool_str.push(bit_to_char(bit));
            };
        } 
        run_time = start.elapsed(); 
        
        println!("\x1b[1;32m\n  Bitwise implementation\x1b[0m: {run_time:?}");
        println!("  +----------+----------+");
        println!("  | binary   | bool     |\n  +----------+----------+");
        println!("  | {} | {} |\n  +----------+----------+", bin_str, bool_str);
    }

    bool_mask.set_key(0);
    let mut key: String = int_to_binary_str(
        bool_mask.get_key(), 
        Some("\x1b[1;32m"),
        Some("\x1b[1;31m")); 
    
    println!("\nInitial key        : {key}"); 
    for i in (0..8).step_by(2) {
        let v = { if i >= 6 { i - 1 } else { i } };
        bool_mask.set_bit(v, true);
        key = int_to_binary_str(
            bool_mask.get_key(), Some("\x1b[1;32m"), Some("\x1b[1;31m")
        );
        println!("Setting bit #{} to 1: {key}\x1b[0m", v + 1);
    }

    println!("\n\x1b[1;32mSimple bitwise operation examples:\x1b[0m");
    simple_bitwise_functions();

}
