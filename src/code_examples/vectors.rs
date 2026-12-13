

/// # Vector Creation and Data population
/// There are multiple ways to instantiate a vector. How the vector gets 
/// populated with data is the main difference. 
///
/// ## Using 'from'
/// A vector can be populated by passing an array to the `from()` method:
/// ```
/// let nums: Vec<u8> = Vec::from([1, 2, 3]);
/// ```
///
/// ## Manual population
/// Another method is to initialize an empty vector then populate values in 
/// a for loop using the `push()` method.
/// ```
/// let input_numbers: [u8] = [1, 2, 3]; 
/// let mut nums: Vec<u8> = Vec::new();
/// for n in input_numbers {
///     nums.push(n);
/// }
/// ```
///
/// ## Macro method
/// A macro for vector creation is also available:
/// ```
/// let names: Vec<&'static str> = vec!["D-Pad", "QueenKai"];
/// ```
fn build_and_populate(input_vals: [u8;5]) -> Vec<u8> {
  
    // Using 'from'
    let _characters: Vec<char> = Vec::from(['a', 'b', 'c']);

    // Macro method
    let _names: Vec<&'static str> = vec!["D-Pad", "QueenKai"];

    // Manual population
    let mut nums: Vec<u8> = Vec::new();
    for n in input_vals {
        nums.push(n);
    };
    nums

}


/// # Iterator Methods: 
/// There are several iterator methods that can be called and chained together
/// from vectors. The first two worth mentioning are `iter()` and `into_iter()`
///
/// ## Iterators: iter() vs into_iter()
///  - **iter()**     : Gives &T. After calling `iter()`, the original vector 
///                     remains usable.  
/// 
///  - **into_iter()**: Gives T. Consumes the original vector, which means
///                     the original vector is no longer usable afterwards.
///
/// **Additional context**: Calling `into_iter()` on a `&Vec<T>` type 
/// delegates to `iter()` and yields `&T` instead.
///
/// ## Transformers: filter(), map(), and filter_map()
/// The filter method takes in a closure and returns all values that meet
/// the condition. 
/// **Example**:
/// ```
/// let filtered: Vec<u8> = Vec::from([1, 2, 3, 4, 5, 6, 7])
///     .into_iter()
///     .filter(|x| x % 2 == 0)
///     .collect();
/// ```
///
/// ## Sizing: take(n), skip(n), enumerate():
/// Adjusts which values flow through.
///
/// ## Consumers: collect(), sum(), fold(), for_each()
/// These drive the chain. Nothing runs until one of these are called.
fn iterator_methods(vector: Vec<u8>) {

    // Filter functionality
    println!("Before filter: {vector:?}");
    let filtered: Vec<u8> = vector
        .into_iter()
        .filter(|x| *x > 5)
        .collect(); 
    println!("After filter: {filtered:?}");

    // FIXME: Needs map(), filter_map(), take(), skip(n), enumerate()

}


pub fn run() {

    let vector: Vec<u8> = build_and_populate([2, 3, 5, 8, 13]);
    iterator_methods(vector);

}

