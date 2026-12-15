

#[derive(Debug)]
enum ServerStatus { Running, Down }

impl std::fmt::Display for ServerStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Running => write!(f, "Server::Running"),
            Self::Down => write!(f, "Server::Down")
        }
    }
}


// -------------------------- Conversion traits ---------------------------- //
impl From<ServerStatus> for u8 {
    fn from(s: ServerStatus) -> Self {
        match s {
            ServerStatus::Running => 1,
            ServerStatus::Down => 0
        }
    }
}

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


// --------------------------- Custom Traits ------------------------------- //
pub trait BasicAbilities {
    fn attack() -> u32;
    fn defend() -> u32;
}

pub trait MagicAbilities {
    fn cast_healing() -> u32;
    fn cast_buff() -> u32;
}


// --------------------------- Run function -------------------------------- //
pub fn run() {

    let up = ServerStatus::Running;
    print!("Server status from enum ({up}): ");
    
    let up_status_code: u8 = up.into();
    println!("{up_status_code}");

    let down_status_code: u8 = 0;
    match <u8 as TryInto<ServerStatus>>::try_into(down_status_code) {
        Ok(s) => println!("ServerStatus from u8 ({down_status_code}): {s}"),
        Err(e) => println!("{e}")
    };

}


