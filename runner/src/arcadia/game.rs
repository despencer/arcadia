use std::io::{Result, Error, ErrorKind};
use crate::arcadia::common::Id;
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::control::Sampler;

#[derive(Default)]
pub struct Manager
{
 ante: Sampler,
 winner: Sampler,
 loser: Sampler
}

impl Manager
{
 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
  self.ante.load(reader)?;
  self.winner.load(reader)?;
  self.loser.load(reader)
 }
 pub fn save(&self, target: &mut Writer) -> Result<()>
 {
  self.ante.save(target)?;
  self.winner.save(target)?;
  self.loser.save(target)
 }
}

pub struct Game
{
 id: Id<Game>,
}

pub enum Gaming
{
 Announcement { id: Id<Game> },
}

impl Gaming
{
 const ANNOUNCEMENT: u8 = 1;

 fn version() -> u8 { 1 }
 fn kind(&self) -> u8
 {
  match self
    {
    Self::Announcement {..} => Self::ANNOUNCEMENT,
    }
 }
}

impl Factory for Gaming
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  if reader.u8()? > Self::version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown gaming interface version")); }

  let utype = reader.u8()?;
  let gam = match utype
        {
        Self::ANNOUNCEMENT => Self::Announcement { id: Id::<Game>::load(reader)? },
        _ => return Err(Error::new(ErrorKind::InvalidData, "Unknown gaming interface"))
        };
  Ok(gam)
 }
}

impl Stored for Gaming
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u8(Self::version())?;
  writer.u8(self.kind())?;
  match self
    {
    Self::Announcement {id} => id.save(writer)?,
    }
  Ok( () )
 }
}
