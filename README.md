# Code Examples
These are code examples that I've written to use as a reference when I forget 
something about how Rust works.

## Variables
Declare variables with the `let` keyword. All variables in Rust are immutable
by default. Add the `mut` keyword to make a variable mutable. Type annotations
are done with a colon. Most of the time, annotations can be inferred if you
assign a value when declaring the variable.
```rust
// Simple variable declaration.
let x = 15;

// Mutable variable declaration 
let mut y = 12;

// Variable declared with a type annotation.
let z: u8 = 120;
```
Integers get a default type of `i32` if a type isn't provided with annotations.
Integer types can be prefixed with `u` or `i` where **u** is *unsigned* and 
**i** is *signed*. The number attached to the prefix is the number of bits in 
the number. The maximum size in Rust is **128**. *Examples*: `i8`, `u16`,
`u32`, `i64`, `u128`.

## Arrays 
Arrays are stack allocated in Rust, and must have their sizes known at compile 
time. Their size is constant and all values in the array must be declared at 
the same time. If an array is declared with a length of 3, then all 3 values 
must be assigned at the same time.
```rust
let nums: [u8;4];
num = [5, 10, 15];      // <- Will NOT compile. Length of 4 not satisfied
num = [5, 10, 15, 20];  // <- WILL compile
```
If all values can be the same to start, then we can use the repeating syntax
to assign all values at once.
```rust 
let verbose_declaration:   [u8;4] = [1, 1, 1, 1];
let shorthand_declaration: [u8;4] = [1;4];
```
Sizes of arrays being constant, and known at compile time is how the Rust 
compiler allows indexing with `[]` syntax. 
```rust 
let text: [char; 4] = ['d', 'p', 'a', 'd'];
text[2] = 'A';  // <- Valid indexing
text[5] = 'C';  // <- Invalid indexing. Will throw compiler error.
```

## Vector
Vectors are like arrays, but they are heap allocated, and are growable. Unlike
arrays, their size does not to be known at compile time.
```rust 
let mut nums: Vec<u8> = Vec::new();
nums.push(8);
let vals = Vec::from([1, 2, 3]);
```

## HashMaps and BTreeMaps
HashMaps and BTreeMaps are interchangeable, but each have their own use cases:

### HashMap:
Provides O(1) average-time lookups and insertions but offers no 
guaranteed order, making it ideal for caches, frequency counters, and 
scenarios where raw speed is the priority. 

### BTreeMap 
Maintains keys in sorted order with O(log n) operations, enabling efficient 
range queries and deterministic iteration, which is essential for leaderboards,
time-series data, or when keys implement Ord but not Hash.
```rust 
// HashMap declaration
let mut employee: HashMap<&str, String> = HashMap::new();
employee.insert("name", String::from("dpad"));

// BTreeMap declaration
let mut boss: BTreeMap<&str, String> = BTreeMap::new();
boss.insert("name", String::from("joystick")); 
boss.insert("origin", String::from("EU"));

// Both use the 'get' method to access a value, which returns an Option<&V>
match employee.get("name") {
    Some(n) => println!("Hello {n}"),
    None => println!("Who?")
}
```

