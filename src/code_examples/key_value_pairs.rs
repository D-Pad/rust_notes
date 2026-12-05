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

    let mut _person: BTreeMap<&str, String> = BTreeMap::new();

}



