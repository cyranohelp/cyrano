use crate::{Recording, RequirementError};

pub trait Microphone: Send {
    fn start_recording(&self) -> Result<Box<dyn Recording>, RequirementError>;
}
