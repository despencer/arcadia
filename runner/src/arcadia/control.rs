use std::io::{Result, Error, ErrorKind};
use std::collections::{HashMap};
use rand_distr::{Normal, Distribution};
use crate::arcadia::actors::Body;
use crate::arcadia::register::{File, Plain, Queue, Port};
use crate::arcadia::storage::{Reader, Writer, Factory, Stored};
use crate::arcadia::blueprints::BluePrint;
use crate::arcadia::values::{Seed, Asset};
use crate::arcadia::interface::{Universe, Actor};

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

 fn load(&mut self, reader: &mut Reader) -> Result<()> { self.set( reader.u32()? ); Ok(()) }
 fn save(&self, target: &mut Writer) -> Result<()> { target.u32(self.precision) }

}

pub trait Unit
{
 fn utype(&self) -> u16;
 fn version(&self) -> u8;
 fn load(&mut self, version: u8, reader: &mut Reader) -> Result<()>;
 fn save(&self, target: &mut Writer) -> Result<()>;
 fn tick(&mut self, registers: &mut File, body: &mut Body);
 fn make(&mut self, bp: &BluePrint, root: &BluePrint, registers: &mut File, node: &String) -> Result<()>;
}

#[derive(Default)]
pub struct CreditSensor
{
 variator: Variator,
 credits: Port
}

impl Unit for CreditSensor
{
 fn utype(&self) -> u16 { UnitFactory::CREDIT_SENSOR }
 fn version(&self) -> u8 { 1 }

 fn load(&mut self, _version: u8, reader: &mut Reader) -> Result<()>
 {
  self.variator.set( reader.u32()? );
  self.credits = reader.port()?;
  Ok( () )
 }

 fn save(&self, target: &mut Writer) -> Result<()>
 {
  target.u32(self.variator.precision)?;
  target.port(self.credits)?;
  Ok(())
 }

 fn tick(&mut self, registers: &mut File, body: &mut Body)
 {
  *registers.get_mut(self.credits) = self.variator.variate(body.get_credits() as f32);
 }

 fn make(&mut self, bp: &BluePrint, _root: &BluePrint, registers: &mut File, node: &String) -> Result<()>
 {
  self.variator.set( bp.get_u32(0)? );
  self.credits = registers.make::<Plain, f32>(node, "credits");
  Ok(())
 }
}

pub struct BirthSignal
{
 scale: f32,
 threshold: f32,
 variation: u32,
 selector: Normal<f32>,
 credits: Port,
 birth: Port
}

impl Default for BirthSignal
{
 fn default() -> Self
 {
  BirthSignal { scale: 0.0, threshold: 0.0, variation:0, selector: Normal::new(0.0, 1.0).unwrap(), credits:Port(0), birth:Port(0) }
 }
}

impl Unit for BirthSignal
{
 fn utype(&self) -> u16 { UnitFactory::BIRTH_SIGNAL }
 fn version(&self) -> u8 { 1 }

 fn load(&mut self, _version: u8, reader: &mut Reader) -> Result<()>
 {
  self.scale = reader.f32()?;
  self.threshold = reader.f32()?;
  self.variation = reader.u32()?;
  self.selector = Normal::new(0.0, (self.variation as f32)/1000.0).unwrap();
  self.credits = reader.port()?;
  self.birth = reader.port()?;
  Ok( () )
 }

 fn save(&self, target: &mut Writer) -> Result<()>
 {
  target.f32(self.scale)?;
  target.f32(self.threshold)?;
  target.u32(self.variation)?;
  target.port(self.credits)?;
  target.port(self.birth)?;
  Ok(())
 }

 fn tick(&mut self, registers: &mut File, _body: &mut Body)
 {
  let mut rng = rand::thread_rng();
  let credits = registers.get(self.credits);
  let value = (credits / self.scale) + self.threshold;
  *registers.get_mut(self.birth) = self.selector.sample(&mut rng) < value;
 }

 fn make(&mut self, bp: &BluePrint, _root: &BluePrint, registers: &mut File, node: &String) -> Result<()>
 {
  self.scale = bp.get_f32(0)?;
  self.threshold = bp.get_f32(1)?;
  self.variation = bp.get_u32(2)?;
  self.selector = Normal::new(0.0, (self.variation as f32)/1000.0).unwrap();
  self.credits = registers.make::<Plain, f32>(node, "credits");
  self.birth = registers.make::<Plain, bool>(node, "birth");
  Ok( () )
 }
}

#[derive(Default)]
pub struct BirthCredit
{
 giveaway: Sampler,
 birth: Port,
 birthcredits: Port
}

impl Unit for BirthCredit
{
 fn utype(&self) -> u16 { UnitFactory::BIRTH_CREDIT }
 fn version(&self) -> u8 { 1 }

 fn load(&mut self, _version: u8, reader: &mut Reader) -> Result<()>
 {
  self.giveaway.load(reader)?;
  self.birth = reader.port()?;
  self.birthcredits = reader.port()?;
  Ok(())
 }
 fn save(&self, target: &mut Writer) -> Result<()>
 {
  self.giveaway.save(target)?;
  target.port(self.birth)?;
  target.port(self.birthcredits)?;
  Ok(())
 }
 fn tick(&mut self, registers: &mut File, body: &mut Body)
 {
  let birth = registers.get_mut(self.birth);
  if *birth
     {
     *birth = false;
     let giveaway = body.take_credits( self.giveaway.sample() );
     if giveaway.has(1)
        {  registers.push(self.birthcredits, Seed::new(giveaway) ); }
     }
 }

 fn make(&mut self, bp: &BluePrint, _root: &BluePrint, registers: &mut File, node: &String) -> Result<()>
 {
  self.giveaway.set( bp.get_u32(0)?, bp.get_u32(1)? );
  self.birth = registers.make::<Plain, bool>(node, "birth");
  self.birthcredits = registers.make::<Queue, Seed>(node, "birthcredits");
  Ok( () )
 }
}

#[derive(Default)]
pub struct ChildMaker
{
 variator: Variator,
 blueprints: BluePrint,
 birthcredits: Port,
 seeds: Port
}

impl Unit for ChildMaker
{
 fn utype(&self) -> u16 { UnitFactory::CHILD_MAKER }
 fn version(&self) -> u8 { 1 }

 fn load(&mut self, _version: u8, reader: &mut Reader) -> Result<()>
 {
  self.variator.load(reader)?;
  self.blueprints = BluePrint::load(reader)?;
  self.birthcredits = reader.port()?;
  self.seeds = reader.port()?;
  Ok(()) 
 }

 fn save(&self, target: &mut Writer) -> Result<()>
 {
  self.variator.save(target)?;
  self.blueprints.save(target)?;
  target.port(self.birthcredits)?;
  target.port(self.seeds)?;
  Ok(())
 }

 fn tick(&mut self, registers: &mut File, _body: &mut Body)
 {
  while let Some(mut seed) = registers.pop::<Seed>(self.birthcredits)
    {
    let bp = self.blueprints.variate(&self.variator);
    seed.seed = bp.make();
    registers.push(self.seeds, seed);
    }
 }

 fn make(&mut self, bp: &BluePrint, root: &BluePrint, registers: &mut File, node: &String) -> Result<()>
 {
  self.variator.set( bp.get_u32(0)? );
  self.blueprints = bp.get_reference(1, root)?.clone();
  self.birthcredits = registers.make::<Queue, Seed>(node, "birthcredits");
  self.seeds = registers.make::<Queue, Seed>(node, "seeds");
  Ok( () )
 }

}

#[derive(Default)]
pub struct Spawner
{
 seeds: Port,
 output: Port,
}

impl Unit for Spawner
{
 fn utype(&self) -> u16 { UnitFactory::SPAWNER }
 fn version(&self) -> u8 { 1 }

 fn load(&mut self, _version: u8, reader: &mut Reader) -> Result<()>
 {
  self.seeds = reader.port()?;
  self.output = reader.port()?;
  Ok(()) 
 }
 fn save(&self, target: &mut Writer) -> Result<()>
 {
  target.port(self.seeds)?;
  target.port(self.output)?;
  Ok(())
 }
 fn tick(&mut self, registers: &mut File, body: &mut Body)
 {
  while let Some(seed) = registers.pop::<Seed>(self.seeds)
     { registers.push(self.output, Universe::Actor { actor: Actor::Make { parent: body.id(), home: body.home(), seed:seed } }  ); }
 }

 fn make(&mut self, _bp: &BluePrint, _root: &BluePrint, registers: &mut File, node: &String) -> Result<()>
 {
  self.seeds = registers.make::<Queue, Seed>(node, "seeds");
  self.output = registers.make::<Queue, Universe>(node, "/gateway/output");
  Ok(())
 }
}

type UnitCreator = fn() -> Box<dyn Unit>;

pub struct UnitFactory
{
 factory: HashMap<u16, UnitCreator>
}

impl Default for UnitFactory
{
 fn default() -> Self
  {
  let mut factory: HashMap<u16, UnitCreator> = HashMap::new();
  factory.insert(Self::CREDIT_SENSOR, || Box::new(CreditSensor::default()) );
  factory.insert(Self::BIRTH_SIGNAL, || Box::new(BirthSignal::default()) );
  factory.insert(Self::BIRTH_CREDIT, || Box::new(BirthCredit::default()) );
  factory.insert(Self::CHILD_MAKER, || Box::new(ChildMaker::default()) );
  factory.insert(Self::SPAWNER, || Box::new(Spawner::default()) );
  UnitFactory { factory }
  }
}

impl UnitFactory
{
 const CREDIT_SENSOR :u16 = 2;
 const BIRTH_SIGNAL :u16 = 3;
 const BIRTH_CREDIT :u16 = 4;
 const CHILD_MAKER :u16 = 5;
 const SPAWNER :u16 = 6;

 pub fn get (&self, unit: u16) -> Box<dyn Unit>
 {
  (self.factory.get(&unit).unwrap()) ()
 }
}

#[derive(Default)]
pub struct Compartment
{
 components: Vec<Box<Compartment>>,
 units: Vec<Box<dyn Unit>>,
 registers: File,
}

impl std::fmt::Debug for Compartment
{
 fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "Compartment")  }
}

impl Compartment
{
 fn version(&self) -> u8 { 1 }

 pub fn registers(&mut self) -> &mut File { &mut self.registers }

 pub fn tick(&mut self, body: &mut Body)
 {
  for u in &mut self.units
     { u.tick(&mut self.registers, body); }
  for c in &mut self.components
     { c.tick(body); }
 }

 pub fn load(reader: &mut Reader, factory: &UnitFactory) -> Result<Box<Compartment>>
 {
  let mut compartment = Self::default();
  if reader.u8()? > compartment.version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown compartment version")); }

  for _ in 0..reader.count()?
     { compartment.components.push( Compartment::load(reader, factory)? ); }

  for _ in 0..reader.count()?
     {
     let mut unit = factory.get(reader.u16()?);
     let version = reader.u8()?;
     if version > unit.version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown unit version")); }
     unit.load(version, reader)?;
     compartment.units.push(unit);
     }
   compartment.registers.load(reader)?;
   Ok( Box::new(compartment) )
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u8(self.version())?;

  writer.count(self.components.len())?;
  for comp in &self.components
      { comp.save(writer)?;  }

  writer.count(self.units.len())?;
  for unit in &self.units
      {
      writer.u16(unit.utype())?;
      writer.u8(unit.version())?;
      unit.save(writer)?;
      }
   self.registers.save(writer)?;
   Ok(())
 }

 pub fn make(bp: &BluePrint, root: &BluePrint, factory: &UnitFactory) -> Result<Box<Compartment>>
 {
  let BluePrint::Architecture {components, instructions} = bp else { panic!("Wrong blueprint for compartment") };
  let mut compartment = Self::default();

  for ubp in components
      { compartment.components.push( Compartment::make(ubp, root, factory)? ); }

  let node = "/".to_string();
  compartment.make_instructions(instructions, root, factory, &node)?;

  Ok( Box::new(compartment) )
 }

 pub fn make_instructions(&mut self, bp: &BluePrint, root: &BluePrint, factory: &UnitFactory, basenode: &String) -> Result<()>
 {
  match bp
    {
    BluePrint::Instruction {unit, instructions: _} =>
          {
          let mut aunit = factory.get(*unit);
          aunit.make(bp, root, &mut self.registers, basenode)?;
          self.units.push(aunit);
          },
    BluePrint::Compound { node, instructions} =>
          {
          let cnode = File::subnode(basenode, &node);
          for ubp in instructions
              { self.make_instructions(&ubp, root, factory, &cnode)?; }
          },
     _ => return Err(Error::new(ErrorKind::InvalidData, "Invalid instructions for a unit"))
    }
 Ok(())
 }
}
