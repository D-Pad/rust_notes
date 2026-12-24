

// Manual Operation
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


pub fn run() { 
    
    let boolean_byte_key: u8 = 128;
    
    for i in 0..8 { 
        if let Some(b) = bool_from_byte(boolean_byte_key, i) {
            println!("{i}: {b}");
        };
    }

}

