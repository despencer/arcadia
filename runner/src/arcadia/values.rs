use std::io::Result;
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::control::{Compartment, UnitFactory};

#[derive(Debug)]
pub struct Asset
{
 credits: u32,
}

impl Factory for Asset { fn load(source: &mut Reader) -> Result<Self> { Ok( Self { credits: source.u32()? } ) } }
impl Stored for Asset { fn save(&self, writer: &mut Writer) -> Result<()> { writer.u32(self.credits) } }
impl Default for Asset { fn default() -> Self { Self { credits: 0 } }
}

impl Asset
{
 pub fn value(&self) -> u32 { self.credits }

 pub fn make(amount: u32) -> Self { Self { credits: amount }  }

 pub fn has(&self, amount: u32) -> bool { self.credits >= amount }

 pub fn take(&mut self, mut amount: u32) -> Self
 {
  if amount > self.credits { amount = self.credits; }
  self.credits -= amount;
  Asset { credits: amount }
 }

 pub fn take_all(&mut self) -> Self
 {
  let asset = Asset { credits: self.credits };
  self.credits = 0;
  asset
 }

 pub fn deposit(&mut self, amount: u32)
 {
  self.credits = self.credits.saturating_add(amount);
 }
}

#[derive(Debug)]
pub struct Seed
{
 pub credits: Asset,
 pub seed: Box<Compartment>
}

impl Seed
{
 pub fn new(credits: Asset) -> Seed
 {
  Seed { credits: credits, seed: Box::new(Compartment::default()) }
 }
}

impl Factory for Seed
{
 fn load(source: &mut Reader) -> Result<Self>
 {
  let credits = Asset::load(source)?;
  let factory = UnitFactory::default();
  let component = Compartment::load(source, &factory)?;
  Ok( Seed { credits: credits, seed: component } )
 }
}

impl Stored for Seed
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  self.credits.save(writer)?;
  self.seed.save(writer)
 }

}
