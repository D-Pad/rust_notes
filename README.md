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

## Structs
Structs allow us to create custom data structures.
```rust
struct BasicAttacks {
    base_damage: u8,
}

struct MagicCaster {
    base_damage: u8,
    fire_damage: u8,
}

enum Class { Mage(MagicCaster), Warrior(BasicAttacks) }

struct Player {
    health: u8,
    class: Class,
}
```

Struct behaviors can be implement with an `impl` block. These are similar to 
class methods in OOP languages.
```rust
impl BasicAttacks { pub fn base_dmg(&self) -> u8 { self.base_damage } }
impl MagicCaster  { pub fn base_dmg(&self) -> u8 { self.base_damage } }

impl Player {
    pub fn base_damage(&self) -> u8 {
        match self.class {
            Class::Mage(ref sc) => sc.base_dmg(),
            Class::Warrior(ref ba) => ba.base_dmg()
        }
    }
}
```

### Usage
```rust
fn main() {
    
    let player = Player { 
        health: 100,
        class: Class::Mage(
            MagicCaster {
                base_damage: 10,
                fire_damage: 12
            }),
    };
    
    println!("Health: {}", player.health);
    println!("DMG: {}", player.base_dmg());

}
```

## Traits
Rust traits define shared behavior that types can implement, similar to 
interfaces in other languages. Take the `enum` defined below as an example. 
```rust
#[derive(Debug)]
enum ServerWarning { ProcessUnresponsive(usize), ProcessCrashed(usize) }
enum ServerStatus { Running, Down }
```

### From
Traits that allow the `enum` to be converted to and from the `u8` type are 
implemented below. First, we define the `From<ServerStatus>` trait. `From`
is infallible, meaning it cannot fail. This works for the `ServerStatus` to 
`u8` conversion because there are only 2 `ServerStatus` variants, but 256 `u8` 
values.
```rust
impl From<ServerStatus> for u8 {
    fn from(s: ServerStatus) -> Self {
        match s {
            ServerStatus::Running => 1,
            ServerStatus::Down => 0
        }
    }
}
```
Implementing the `From` trait automatically gives you access to `into()`, which
consumes the object and returns the desired data type.
```rust
let up = ServerStatus::Running;
let up_status_code: u8 = up.into();  // 'up' is consumed here
```

### TryFrom
While the `ServerStatus` to `u8` conversion is infallible, the same is not 
true for the `u8` to `ServerStatus`. A `u8` status code of **3** should not be 
converted into an object of type `ServerStatus` because there are only 2
variants of `ServerStatus`.
```rust
impl TryFrom<u8> for ServerStatus {
    type Error = String;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ServerStatus::Down),
            1 => Ok(ServerStatus::Running),
            _ => Err(format!("Invalid status code: {value}"))
        }
    }
}
```

### Custom Traits
The examples so far made use of traits that built into Rust by default. 
Defining your own traits can be incredibly useful as well.
```rust
trait BasicAbilities {
    fn attack() -> u32;
    fn defend() -> u32;
}

trait MagicAbilities {
    fn cast_healing() -> u32;
    fn cast_buff() -> u32;
}
```

## Bitwise Operations
Bitwise operations can be used to manipulate individual bits of a value.

### SHIFT Operator: >> or <<
Shift the bits of a value up or down by `x` amount.
```rust
let x: u8 = 0b11110000;
let y: u8 = x >> 4;
assert_eq!(y, 0b00001111);
```

Bits will "fall off of the end" when pushed beyond the edge.
```rust
let x: u8 = 0b11110000;
let y: u8 = x << 2;
assert_eq!(y, 0b11000000);
```

### NOT Operator: !
Using the **NOT** operator on an integer will invert each bit.
```rust
let x: u8 = 0b01011000;
let y: u8 = !x; 
assert_eq!(y, 0b10100111);
```

### AND Operator: &
The **AND** operator is used on 2 values, and returns a new value that only has
an *ON* value for each bit where value `x` and `y` both have an *ON* value. 
```rust 
let x: u8 = 0b00100001;
let y: u8 = 0b01000001;
assert_eq!(x & y, 0b00000001);
```

### OR Operator: |
An **OR** operation on 2 values returns a new value that has an *ON* bit for
any *ON* bit that either value has.
```rust
let x: u8 = 0b01000001;
let y: u8 = 0b00100001;
assert_eq!(x | y, 0b01100001);
```

### Full Example:
    
```rust
fn main() {

    let mut x: u8;
    let mut y: u8;
    let mut z: u8;
    
    x = 0b11110000;
    y = 0b00001111;  // Shift right 4 bits.
    assert_eq!(y, !x);

    x = 0b11110000;
    y = 0b11000000;  // Shift left 2 bits.
    assert_eq!(x << 2, y);

    x = 0b01011000;
    y = 0b10100111;  // Invert bits
    assert_eq!(y, !x);
    
    x = 0b00100001;
    y = 0b01000001;
    z = 0b00000001;  // Bitwise AND operation
    assert_eq!(x & y, z);
    
    x = 0b00100001;
    y = 0b01000001;
    z = 0b01100001;  // Bitwise OR operation
    assert_eq!(x | y, z);

}
```



