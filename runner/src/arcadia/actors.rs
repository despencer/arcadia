use std::io::{Result, Error, ErrorKind};
use crate::arcadia::common::Id;
use crate::arcadia::commune::Commune;
use crate::arcadia::interface::Hub;
use crate::arcadia::interface;
use crate::arcadia::units::{Compartment, UnitFactory};
use crate::arcadia::values::{Asset, Seed};
use crate::arcadia::storage::{Reader, Writer, Factory, Stored};
use crate::arcadia::places::World;
use crate::arcadia::register::{Port, Queue, File};
use crate::arcadia::game::Gaming;

#[derive(Default, Debug)]
pub struct Gateway
{
 output: Port,
}

impl Gateway
{
 pub fn new(&mut self, registers: &mut File)
 {
  self.output = registers.make::<Queue, interface::Universe>("", "/gateway/output");
 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
   self.output = reader.port()?;
   Ok(())
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
   writer.port(self.output)?;
   Ok(())
 }

 pub fn tick(&mut self, hub: &mut Hub, registers: &mut File, body: &mut Body)
 {
  while let Some(message) = registers.pop::<interface::Universe>(self.output)
    { hub.send(body.commune(), message); }
  for event in hub.mail(body.id())
    {
    match event
      {
      interface::Universe::Actor {actor} =>
              match actor
                  {
                  interface::Actor::Feed {amount, ..} => body.feed(amount),
                  interface::Actor::Bill {amount, ..} => 
                       {
                       if !body.take_credits(amount).has(amount)
                             {  hub.send(body.commune(), interface::Universe::Actor { actor: interface::Actor::Drop { id: body.id() } } );  }
                       },
                  _ => {}
                  },
      interface::Universe::Gaming {message} =>
              match message
                  {
                  Gaming::Announcement {id} => 
                       {
                       if body.get_credits() > 20
                          { hub.send(id, Gaming::Apply { id: body.id(), credits:body.take_credits(20) } ); }
                       },
                  _ => {}
                  },
//      _ => {}
      }
    }
 }

}


#[derive(Default, Debug)]
pub struct Body
{
 id: Id<Actor>,
 commune: Id<Commune>,
 home: Id<World>,
 credits: Asset,
}

impl Body
{
 pub fn id(&self) -> Id<Actor> { self.id }
 pub fn commune(&self) -> Id<Commune> { self.commune }
 pub fn home(&self) -> Id<World> { self.home }

 pub fn new(&mut self, id: Id<Actor>, commune: Id<Commune>, home: Id<World>,  seed: &mut Seed)
 {
  self.id = id;
  self.commune = commune;
  self.home = home;
  self.credits = seed.credits.take_all();
 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
   self.id = Id::load(reader)?;
   self.commune = Id::load(reader)?;
   self.home = Id::load(reader)?;
   self.credits = Asset::load(reader)?;
   Ok(())
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
   self.id.save(writer)?;
   self.commune.save(writer)?;
   self.home.save(writer)?;
   self.credits.save(writer)?;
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

 pub fn feed(&mut self, amount: u32)
 {
  self.credits.deposit(amount);
 }
}

#[derive(Default, Debug)]
pub struct Actor
{
 body: Body,
 gateway: Gateway,
 control: Box<Compartment>
}

impl Actor
{
 fn version(&self) -> u8 { 1 }

 pub fn id(&self) -> Id<Actor> { self.body.id }

 pub fn tick(&mut self, hub: &mut Hub)
 {
  self.gateway.tick(hub, self.control.registers(), &mut self.body);
  self.control.tick(&mut self.body);
 }

 pub fn new(id: Id<Actor>, commune: Id<Commune>, home: Id<World>,  seed: &mut Seed) -> Actor
 {
  let mut actor = Actor::default();
  std::mem::swap(&mut actor.control, &mut seed.seed);
  actor.body.new(id, commune, home, seed);
  actor.gateway.new(actor.control.registers());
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
   actor.gateway.load(reader)?;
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
   self.gateway.save(writer)?;
   self.control.save(writer)?;
   Ok(())
 }
}