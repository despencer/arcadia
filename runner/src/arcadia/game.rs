use std::io::{Result, Error, ErrorKind};
use crate::arcadia::common::Id;
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::interface::{Hub, Universe};
use crate::arcadia::control::Sampler;
use crate::arcadia::places::World;
use crate::arcadia::values::Asset;

#[derive(Default)]
pub struct Generator
{
 ante: Sampler,
 winner: Sampler,
 loser: Sampler,
}

impl Generator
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
 fn sample(&self, hub: &mut Hub) -> Game
 {
  Game { id: hub.gen_id(), ante: self.ante.sample_asset(), winner: self.winner.sample_asset(), loser: self.loser.sample_asset() }
 }
}

#[derive(Default)]
pub struct Manager
{
 pub world: Id<World>,
 generator: Generator,
}

impl Manager
{
 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
  self.generator.load(reader)
 }

 pub fn save(&self, target: &mut Writer) -> Result<()>
 {
  self.generator.save(target)
 }

 pub fn tick(&mut self, hub: &mut Hub)
 {
  self.generator.sample(hub).announce(self.world, hub);
 }
}

pub struct Game
{
 id: Id<Game>,
 ante: Asset,
 winner: Asset,
 loser: Asset,
}

impl Game
{
 pub fn announce(&self, target: Id<World>, hub: &mut Hub)
 {
//  hub.send(target, Universe::Gaming { message: Gaming::Announcement { id: self.id } } );
  hub.send(target, Gaming::Announcement { id: self.id } );
 }
}

pub enum Gaming
{
 Announcement { id: Id<Game>,  },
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
    Self::Announcement {id} => { id.save(writer)?; },
    }
  Ok( () )
 }
}

impl From<Gaming> for Universe { fn from(message: Gaming) -> Self { Self::Gaming { message: message } } }
