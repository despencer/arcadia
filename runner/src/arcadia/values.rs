use std::io::Result;
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::control::{Compartment, UnitFactory};

#[derive(Debug)]
pub struct Seed
{
 pub credits: u32,
 pub seed: Box<Compartment>
}

impl Seed
{
 pub fn new(credits: u32) -> Seed
 {
  Seed { credits: credits, seed: Box::new(Compartment::default()) }
 }
}

impl Factory for Seed
{
 fn load(source: &mut Reader) -> Result<Self>
 {
  let credits = source.u32()?;
  let factory = UnitFactory::default();
  let component = Compartment::load(source, &factory)?;
  Ok( Seed { credits: credits, seed: component } )
 }
}

impl Stored for Seed
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u32(self.credits)?;
  self.seed.save(writer)
 }

}
