use std::io::Result;
use rand_distr::{Normal, Distribution};
use crate::arcadia::storage::{Reader, Writer};
use crate::arcadia::values::Asset;

pub struct Sampler
{
 nominal: u32,
 precision: u32,
 selector: Normal<f32>
}

impl Default for Sampler
{
 fn default() -> Self
 {
  Sampler { nominal: 0, precision: 1000, selector: Normal::new(0.0, 1.0).unwrap() }
 }
}

impl Sampler
{
 pub fn set(&mut self, value: u32, variance: u32)
 {
  self.nominal = value;
  self.precision = variance;
  self.selector = Normal::new(self.nominal as f32, (self.nominal as f32)*(self.precision as f32)/1000.0).unwrap();
 }

 pub fn sample(&self) -> u32
 {
  let mut rng = rand::thread_rng();
  let r = self.selector.sample(&mut rng);
  if r <= 0.0
     { return 0; }
  r as u32
 }

 pub fn sample_asset(&self) -> Asset
 {
  Asset::make(self.sample())
 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
  self.set(reader.u32()?, reader.u32()?);
  Ok(())
 }

 pub fn save(&self, target: &mut Writer) -> Result<()>
 {
  target.u32(self.nominal)?;
  target.u32(self.precision)
 }
}

pub struct Variator
{
 precision: u32,
 selector: Normal<f32>
}

impl Default for Variator
{
 fn default() -> Self
 {
  Variator { precision: 0, selector: Normal::new(0.0, 1.0).unwrap() }
 }
}

impl Variator
{
 pub fn set(&mut self, value: u32)
 {
  self.precision = value;
  self.selector = Normal::new(1.0, (self.precision as f32)/1000.0).unwrap();
 }

 pub fn variate(&self, value: f32) -> f32
 {
  let mut rng = rand::thread_rng();
  self.selector.sample(&mut rng) * value
 }

 pub fn variate_u32(&self, value: u32) -> u32
 {
  let r = self.variate(value as f32);
  if r <= 0.0
     { return 0; }
  if r >= 2_000_000_000.0
     { return 2_000_000_000; }
  r as u32
 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()> { self.set( reader.u32()? ); Ok(()) }
 pub fn save(&self, target: &mut Writer) -> Result<()> { target.u32(self.precision) }
}

#[derive(Default)]
pub struct Countdown
{
 ticks: u32
}

impl Countdown
{
 pub fn new(start: u32) -> Self { Countdown { ticks: start } }
 pub fn load(reader: &mut Reader) -> Result<Self> { Ok( Countdown { ticks: reader.u32()? } ) }
 pub fn save(&self, target: &mut Writer) -> Result<()> { target.u32(self.ticks) }
 pub fn set(&mut self, value: u32) { self.ticks = value; }
 pub fn tick(&mut self) -> bool
 {
  if self.ticks > 0
    { self.ticks -= 1; false }
  else { true }
 }
}

#[derive(Default)]
pub struct IntervalScheduler
{
 period: u32,
 timer: Countdown,
}

impl IntervalScheduler
{
 pub fn load(reader: &mut Reader) -> Result<Self> { Ok( IntervalScheduler { period: reader.u32()?, timer: Countdown { ticks: reader.u32()? } } ) }
 pub fn save(&self, writer: &mut Writer) -> Result<()> { writer.u32(self.period)?; self.timer.save(writer) }
 pub fn tick(&mut self) -> bool
 {
  let ret = self.timer.tick();
  if ret { self.timer.set(self.period) }
  ret
 }

}