

// Helper functions 
/// # Integer to Binary String Conversion
/// For debugging purposes only.
/// 
/// ## Parameters
///  - **int**: Returns a string of binary characters.
fn int_to_binary_str(int: u8) -> String {
    
    let mut bin_str: String = String::new();
    let mut x: u8 = int; 

    for i in (0..8).rev() {
        
        let y = 2_u8.pow(i);
        
        if x >= y {
            x -= y;
            bin_str.push('1');
        }
        else {
            bin_str.push('0');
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
    
    fn set_bit(&mut self, index: usize, value: bool) {
        assert!(index < 8);
        let mask = 0b1000_0000u8 >> index;
        if value {
            self.key |= mask;   // turn the bit on
        } else {
            self.key &= !mask;  // turn the bit off
        }
    }

}


pub fn run() { 
   
    println!("\x1b[1;36mBoolean Mask from u8 examples:\x1b[0m");
    let mut bool_str = String::new();
  
    fn bit_to_char(bit: bool) -> char {
        if bit { 'T' } else { 'F' }
    }

    for byte_key in [128_u8, 254_u8, 3_u8] {
      
        println!("\n\x1b[1;33m ------ BIT MAP: {byte_key} ------\x1b[0m");
        let bin_str = int_to_binary_str(byte_key);

        println!("\x1b[1;32m  Manual implementation:\x1b[0m");
        println!("  +----------+----------+");
        println!("  | binary   | bool     |\n  +----------+----------+");
        
        bool_str.clear();
        for i in 0..8 {
            if let Some(bit) = bool_from_byte(byte_key, i) {
                bool_str.push(bit_to_char(bit));
            };
        }
        println!("  | {} | {} |\n  +----------+----------+", bin_str, bool_str);

        println!("\x1b[1;32m\n  Bitwise operator implementation:\x1b[0m");
        println!("  +----------+----------+");
        println!("  | binary   | bool     |\n  +----------+----------+");
        
        let bool_mask = BoolMask::new(byte_key); 
        bool_str.clear();
        for i in 0..8 {
            if let Some(bit) = bool_mask.get_bit(i as usize) {
                bool_str.push(bit_to_char(bit));
            };
        } 
        println!("  | {} | {} |\n  +----------+----------+", bin_str, bool_str);
    }

    const X: u8 = 253;
    let b_str: String = int_to_binary_str(X);
    println!("\n{X} = {b_str}");
}
