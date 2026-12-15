use std::io::{Result, Error, ErrorKind};
use crate::arcadia::common::Id;
use crate::arcadia::commune::Commune;
use crate::arcadia::interface::{OldInterface, Hub};
use crate::arcadia::interface;
use crate::arcadia::control::{Compartment, UnitFactory};
use crate::arcadia::values::{Asset, Seed};
use crate::arcadia::storage::{Reader, Writer, Factory, Stored};
use crate::arcadia::places::World;
use crate::arcadia::register::{Port, Queue, File};

/*#[derive(Default, Debug)]
pub enum ActorInside
{
 #[default]
 Empty,
 Make { seed: Seed }
}

impl ActorInside
{
 const EMPTY: u8 = 1;
 const MAKE: u8 = 2;
 fn version() -> u8 { 1 }
}

impl Factory for ActorInside
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  if reader.u8()? > Self::version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown actorinside interface version")); }

  let utype = reader.u8()?;
  let act = match utype
        {
        Self::EMPTY => Self::Empty { },
        Self::MAKE => Self::Make { seed: Seed::load(reader)? },
        _ => return Err(Error::new(ErrorKind::InvalidData, "Unknown actorinside interface"))
        };
  Ok(act)
 }
}

impl Stored for ActorInside
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u8(Self::version())?;
  match self
    {
    Self::Empty => { writer.u8(Self::EMPTY)? },
    Self::Make {seed} =>
           { writer.u8(Self::MAKE)?; seed.save(writer)? },
    }
  Ok( () )
 }
}*/

#[derive(Default, Debug)]
pub struct Body
{
 id: Id<Actor>,
 commune: Id<Commune>,
 home: Id<World>,
 credits: Asset,
 output: Port,
// inside: OldInterface<ActorInside>,
}

impl Body
{
 pub fn id(&self) -> Id<Actor> { self.id }
 pub fn home(&self) -> Id<World> { self.home }

 pub fn new(&mut self, id: Id<Actor>, commune: Id<Commune>, home: Id<World>,  seed: &mut Seed, compartment: &mut Compartment)
 {
  self.id = id;
  self.commune = commune;
  self.home = home;
  self.credits = seed.credits.take_all();
  self.output = compartment.make_port::<Queue, interface::Universe>("/gateway/output");
 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
   self.id = Id::load(reader)?;
   self.commune = Id::load(reader)?;
   self.home = Id::load(reader)?;
   self.credits = Asset::load(reader)?;
   self.output = reader.port()?;
//   self.inside.load(reader)?;
   Ok(())
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
   self.id.save(writer)?;
   self.commune.save(writer)?;
   self.home.save(writer)?;
   self.credits.save(writer)?;
   writer.port(self.output)?;
//   self.inside.save(writer)?;
   Ok(())
 }

 pub fn get_credits(&self) -> u32
 {
   self.credits.value()
 }

 pub fn take_credits(&mut self, amount: u32) -> Asset
 {
  self.credits.take(amount)
 }

/* pub fn birth(&mut self, seed: Seed)
 {
  log::debug!("Body birth request {:?} have {:?}", seed.credits, self.credits);
  self.inside.put( ActorInside::Make { seed: seed } );
 }*/

 pub fn billing(&mut self, amount: u32, hub: &mut Hub)
 {
  let value = self.credits.take(amount);
  if !value.has(amount)
    {  hub.send(self.commune, interface::Universe::Actor { actor: interface::Actor::Drop { id: self.id } } );  }
 }

 pub fn feed(&mut self, amount: u32)
 {
  self.credits.deposit(amount);
 }

 pub fn tick(&mut self, hub: &mut Hub, registers: &mut File)
 {
  while let Some(message) = registers.pop::<interface::Universe>(self.output)
    { hub.send(self.commune, message); }
/*  while let Some(event) = self.inside.get()
    {
     match event
       {
         ActorInside::Make {seed} => 
              {
              log::info!("Actor::Make {:?} {:?}", self.id, &seed);
              hub.send(self.commune, interface::Universe::Actor { actor: interface::Actor::Make { parent: self.id, home: self.home, seed:seed } } );
              }, 
         _ => {}
       }
    }*/
  for event in hub.mail(self.id)
    {
    match event
      {
      interface::Universe::Actor {actor} =>
              match actor
                  {
                  interface::Actor::Feed {amount, ..} => self.feed(amount),
                  interface::Actor::Bill {amount, ..} => self.billing(amount, hub),
                  _ => {}
                  }
      }
    }
 }
}

#[derive(Default, Debug)]
pub struct Actor
{
 body: Body,
 control: Box<Compartment>
}

impl Actor
{
 fn version(&self) -> u8 { 1 }

 pub fn get_id(&self) -> Id<Actor>
 { self.body.id }

 pub fn tick(&mut self, hub: &mut Hub)
 {
  self.body.tick(hub, self.control.registers());
  self.control.tick(&mut self.body);
 }

 pub fn new(id: Id<Actor>, commune: Id<Commune>, home: Id<World>,  seed: &mut Seed) -> Actor
 {
  let mut actor = Actor::default();
  std::mem::swap(&mut actor.control, &mut seed.seed);
  actor.body.new(id, commune, home, seed, &mut actor.control);
  actor
 }
}

impl Factory for Actor
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
   let mut actor = Actor::default();
   if reader.u8()? > actor.version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown actor version")); }
   actor.body.load(reader)?;
   let factory = UnitFactory::default();
   actor.control = Compartment::load(reader, &factory)?;
   log::debug!("Actor {:?} loaded, {:?} credits", actor.body.id, actor.body.credits);
   Ok(actor)
 }
}

impl Stored for Actor
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
   log::debug!("Saving actor {:?}", self.body.id);
   writer.u8(self.version())?;
   self.body.save(writer)?;
   self.control.save(writer)?;
   Ok(())
 }
}