use std::io::{Result};
use crate::arcadia::storage::{Reader,Writer};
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