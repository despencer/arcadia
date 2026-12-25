use std::io::{Result, Error, ErrorKind};
use crate::arcadia::common::Id;
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::interface::{Hub, Universe};
use crate::arcadia::interface;
use crate::arcadia::actors::Actor;
use crate::arcadia::control::{Sampler, Countdown, IntervalScheduler};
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
  Game { id: hub.gen_id(), waiting: Countdown::new(10),
         ante: self.ante.sample_asset(), winner: self.winner.sample_asset(), loser: self.loser.sample_asset(),
         participants: vec![] }
 }
}

#[derive(Default)]
pub struct Manager
{
 pub world: Id<World>,
 generator: Generator,
 scheduler: IntervalScheduler,
 games: Vec<Game>,
}

impl Manager
{
 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
  self.generator.load(reader)?;
  self.scheduler = IntervalScheduler::load(reader)?;
  reader.vec(&mut self.games)
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
  self.generator.save(writer)?;
  self.scheduler.save(writer)?;
  writer.vec(&self.games)
 }

 pub fn tick(&mut self, hub: &mut Hub)
 {
  for g in &mut self.games
    { g.tick(hub); }
  for g in self.games.extract_if(.., |game| game.schedule())
    { g.finish(hub); }
  if self.scheduler.tick()
    {
    let game = self.generator.sample(hub);
    game.announce(self.world, hub);
    self.games.push(game);
    }
 }
}

pub struct Game
{
 id: Id<Game>,
 waiting: Countdown,
 ante: Asset,
 winner: Asset,
 loser: Asset,
 participants: Vec<Id<Actor>>,
}

impl Game
{
 fn version() -> u8 { 1 }

 pub fn announce(&self, target: Id<World>, hub: &mut Hub)
 {
  hub.register(self.id);
  hub.send(target, Gaming::Announcement { id: self.id } );
 }

 pub fn finish(&self, hub: &mut Hub)
 {
  hub.remove(self.id);
 }

 pub fn tick(&mut self, hub: &mut Hub)
 {
  for event in hub.mail(self.id)
    {
    match event
      {
      Universe::Gaming {message} =>
              match message
                  {
                  Gaming::Apply {id, mut credits} =>
                      {
                      if !self.participants.contains(&id) && credits.has(self.ante.value())
                         { 
                         self.participants.push(id); 
                         let rest = credits.take(self.ante.value());
                         if rest.has(1)
                             { hub.send(id, interface::Actor::Feed { id: id, amount: rest.value() } ); }
                         }
                      else
                         { hub.send(id, interface::Actor::Feed { id: id, amount: credits.value() } ); }
                      },
                  _ => {}
                  },
      _ => {}
      }
    }
 }

 pub fn schedule(&mut self) -> bool
 {
  self.waiting.tick()
 }
}

impl Factory for Game
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  if reader.u8()? > Self::version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown game version")); }
  let game = Game { id: Id::load(reader)?, waiting: Countdown::load(reader)?, 
                    ante: Asset::load(reader)?, winner: Asset::load(reader)?, loser: Asset::load(reader)?,
                    participants: Vec::<Id<Actor>>::load(reader)? };
  Ok(game)
 }
}

impl Stored for Game
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u8(Self::version())?;
  self.id.save(writer)?;
  self.waiting.save(writer)?;
  self.ante.save(writer)?;
  self.winner.save(writer)?;
  self.loser.save(writer)?;
  writer.vec(&self.participants)
 }
}

pub enum Gaming
{
 Announcement { id: Id<Game>,  },
 Apply { id: Id<Actor>, credits: Asset, },
}

impl Gaming
{
 const ANNOUNCEMENT: u8 = 1;
 const APPLY:        u8 = 2;

 fn version() -> u8 { 1 }
 fn kind(&self) -> u8
 {
  match self
    {
    Self::Announcement {..} => Self::ANNOUNCEMENT,
    Self::Apply {..} => Self::APPLY,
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
        Self::APPLY => Self::Apply { id: Id::<Actor>::load(reader)?, credits: Asset::load(reader)?  },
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
    Self::Apply {id, credits} => { id.save(writer)?; credits.save(writer)?; },
    }
  Ok( () )
 }
}
