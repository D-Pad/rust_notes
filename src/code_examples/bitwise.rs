
/// # Boolean From Byte Key
/// Takes in a u8 value, and an index to return a boolean value from a specific
/// bit. This was my best attempt at a manual implementation without bitwise
/// operations.
fn bool_from_byte(key: u8, index: usize) -> Option<bool> {
    
    if index > 7 {
        return None;
    }
    
    let shifted_index: usize = (7_i8 - (index as i8)).abs() as usize;
    let mut remainder: u8 = key;
    
    for i in (shifted_index..8).rev() {

        let x: u8 = 2_u8.pow(i as u32);
        let bit_val: bool;
        
        if remainder >= x {
            bit_val = true;
            remainder -= x;
        }
        else {
            bit_val = false;
        }
        
        if i == shifted_index {
            return Some(bit_val);
        }
        
    }
    
    None
    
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
    
    for boolean_byte_key in [128_u8, 254_u8, 3_u8] {
        
        println!("\x1b[1;33mbit key: {boolean_byte_key}\x1b[0m");
        
        println!("\nManual implementation:\n");
        println!("index | bit | bool\n--------------------");
        for i in 0..8 {
            if let Some(b) = bool_from_byte(boolean_byte_key, i) {
                let n: u8 = if b { 1 } else { 0 };
                println!("{i}     | {n}   | {b}");
                 
            };
        }

        println!("\nBitwise operator implementation:\n");
        println!("index | bit | bool\n--------------------");
        let bool_mask = BoolMask::new(boolean_byte_key); 
        for i in 0..8 {
            if let Some(b) = bool_mask.get_bit(i as usize) {
                let n: u8 = if b { 1 } else { 0 };
                println!("{i}     | {n}   | {b}");
            };
        } 
    }
}
