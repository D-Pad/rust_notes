use std::collections::{HashMap, BTreeMap};


pub fn run() {
 
    // Hash Map declaration
    let mut passwords: HashMap<&str, String> = HashMap::new();
   
    // Use the 'get' method to access a value. Returns Option<&V>
    const SITE: &str = "youtube"; 
    if let None = passwords.get(SITE) {
        // Add new keys and values using the insert method. 
        passwords.insert(SITE, String::from("my_strong_password"));
    };

    match passwords.get(SITE) {
        Some(p) => {
            println!("'{SITE}' password: {p}");
        },
        None => {
            println!("No password for {SITE} found");
        }
    }

    // Binary Tree Maps are interchangeable with Hash Maps, but both have their
    // own use cases as well. HashMaps usually have faster lookup times for 
    // random access, but BTreeMaps are better when the insert order of the 
    // data needs to be remembered.
    let mut person: BTreeMap<&str, String> = BTreeMap::new();
    person.insert("name", String::from("dpad")); 
    person.insert("origin", String::from("US"));

    match person.get("name") {
        Some(n) => println!("Name: {n}"),
        None => println!("Couldn't find 'name' in B-Tree")
    };

}



