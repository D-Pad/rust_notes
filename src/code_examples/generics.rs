
/// # Message Struct 
/// A simple struct for holding message data
struct Message {
    data: &'static str 
}

impl Message {
    
    fn new(data: &'static str) -> Self {
        Self { data }
    }

} 


/// # Text Entries
/// A struct type for storing messages. Notice the lifetimes and constants.
/// Lifetimes must be ordered before constants. The sample code below this line
/// will not compile.
/// ```
/// struct TextEntries<const N: usize, 'a> {}
/// ```
/// ## N Constant
/// The purpose of the N constant is to allow us to pass arrays of multiple 
/// lengths into the TextEntries struct. Without it, the array would need to 
/// be a fixed size, and all instances of TextEntries would have the same 
/// amount of storage space.
///
struct TextEntries<'a, const N: usize> {
    messages: &'a[Message;N]
}

impl<'a, const N: usize> TextEntries<'a, N> {
    
    fn new(msgs: &'a[Message;N]) -> Self {
        Self { messages: msgs }
    }

    fn read_aloud(&self) {
        for m in self.messages {
            println!("{}", m.data);
        }
    }

}


pub fn run() {

    let msgs: [Message;3] = [
        Message::new("Order groceries"),
        Message::new("Deposit check"),
        Message::new("Mow yard")
    ];
    
    let to_do_list: TextEntries<3> = TextEntries::new(&msgs);
    to_do_list.read_aloud();

    let colors: [Message;5] = [
        Message::new("#FF0011"),
        Message::new("#44FD98"),
        Message::new("#22FD97"),
        Message::new("#4DFA38"),
        Message::new("#FEED99")
    ];

    let color_list: TextEntries<5> = TextEntries::new(&colors);
    color_list.read_aloud();

}


