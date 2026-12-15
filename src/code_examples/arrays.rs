

const ARRAY_LENGTH: usize = 4;

pub fn run() {

    // Typical array definition
    let _nums: [u8;ARRAY_LENGTH] = [0, 0, 0, 0];

    // Shorthand definition with 4 repeating 0's 
    let _vals: [u8;ARRAY_LENGTH] = [0;ARRAY_LENGTH];

    // Mutable array definition without type annotation
    let mut name = ['a', 'a', 'a', 'a'];
    
    // Modify array values via indexing. Indexing works like this in Rust 
    // because the size is known at compile time. An out of bounds index will 
    // throw a compiler error instead of a runtime error when using constant
    // values as the index.
    name[0] = 'd';
    name[1] = 'p';
    name[3] = 'd';
 
    // Runtime errors are still possible though, if the index value is a  
    // variable.
    for i in 0..4 {
        if i >= ARRAY_LENGTH {
            break; // or else the next line will cause a panic because
                   // 'i' will equal 4, and 3 is the maximum index. 
        }
        println!("i = {i}, name[{i}] = {}", name[i]);
    }

    // Iterate through each item of the array
    print!("Arrays: Hello, I am ");
    for ch in name {
        print!("{ch}");
    }
    println!("!");

}


