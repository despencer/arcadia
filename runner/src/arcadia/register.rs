use std::io::{Result, Error, ErrorKind};
use std::collections::{VecDeque};
use crate::arcadia::storage::{Reader, Writer, Stored, Factory};
use crate::arcadia::values::Seed;
use crate::arcadia::interface::Universe;

pub struct Plain;
pub struct Queue;

pub trait PlainAccess<T>
{
 fn get(&self) -> &T;
 fn get_mut(&mut self) -> &mut T;
}

pub trait QueueAccess<T>
{
 fn push(&mut self, value:T);
 fn pop(&mut self) -> Option<T>;
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Port(pub usize);

pub enum Data
{
 FValue { value: f32 },
 BValue { value: bool },
 Seed { value: Seed },
 Message { value: Universe },
}

impl Data
{
 const FLOAT: u8 = 1;
 const BOOL: u8 = 2;
 const SEED: u8 = 3;
 const MESSAGE: u8 = 4;
}

impl Stored for Data
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  match &self
    {
    Self::FValue {value} => { writer.u8(Self::FLOAT)?; writer.f32(*value) },
    Self::BValue {value} => { writer.u8(Self::BOOL)?; writer.bool(*value) },
    Self::Seed {value} => { writer.u8(Self::SEED)?; value.save(writer) },
    Self::Message {value} => { writer.u8(Self::MESSAGE)?; value.save(writer) },
    }
 }
}

impl Factory for Data
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  let value = match reader.u8()?
    {
    Self::FLOAT => Self::FValue { value: reader.f32()? },
    Self::BOOL => Self::BValue { value: reader.bool()? },
    Self::SEED => Self::Seed { value: Seed::load(reader)? },
    Self::MESSAGE => Self::Message { value: Universe::load(reader)? },
    _ => return Err(Error::new(ErrorKind::InvalidData, "Unknown value"))
    };
  Ok( value )
 }
}

impl From<f32> for Data { fn from(value: f32) -> Self { Self::FValue { value: value } } }
impl From<bool> for Data { fn from(value: bool) -> Self { Self::BValue { value: value } } }
impl From<Seed> for Data { fn from(value: Seed) -> Self { Self::Seed { value: value } } }
impl From<Universe> for Data { fn from(value: Universe) -> Self { Self::Message { value: value } } }

impl TryFrom<Data> for f32
{
 type Error = &'static str; 
 fn try_from(data: Data) -> std::result::Result<f32, Self::Error>
 {
   let Data::FValue { value } = data else { return Err("Wrong data type"); };
    Ok(value)
  }
}

impl TryFrom<Data> for bool
{
 type Error = &'static str; 
 fn try_from(data: Data) -> std::result::Result<bool, Self::Error>
 {
   let Data::BValue { value } = data else { return Err("Wrong data type"); };
    Ok(value)
  }
}

impl TryFrom<Data> for Seed
{
 type Error = &'static str; 
 fn try_from(data: Data) -> std::result::Result<Seed, Self::Error>
 {
   let Data::Seed { value } = data else { return Err("Wrong data type"); };
    Ok(value)
  }
}

impl TryFrom<Data> for Universe
{
 type Error = &'static str; 
 fn try_from(data: Data) -> std::result::Result<Universe, Self::Error>
 {
   let Data::Message { value } = data else { return Err("Wrong data type"); };
    Ok(value)
  }
}

impl PlainAccess<bool> for Data
{
 fn get(&self) -> &bool
  {
   let Self::BValue {value} = self else { panic!("Wrong data type") };
   value
  }
 fn get_mut(&mut self) -> &mut bool
  {
   let &mut Self::BValue {ref mut value} = self else { panic!("Wrong data type") };
   value
  }
}

impl PlainAccess<f32> for Data
{
 fn get(&self) -> &f32
  {
   let Self::FValue {value} = self else { panic!("Wrong data type") };
   value
  }
 fn get_mut(&mut self) -> &mut f32
  {
   let &mut Self::FValue {ref mut value} = self else { panic!("Wrong data type") };
   value
  }
}

impl PlainAccess<Seed> for Data
{
 fn get(&self) -> &Seed
  {
   let Self::Seed {value} = self else { panic!("Wrong data type") };
   value
  }
 fn get_mut(&mut self) -> &mut Seed
  {
   let &mut Self::Seed {ref mut value} = self else { panic!("Wrong data type") };
   value
  }
}

impl PlainAccess<Universe> for Data
{
 fn get(&self) -> &Universe
  {
   let Self::Message {value} = self else { panic!("Wrong data type") };
   value
  }
 fn get_mut(&mut self) -> &mut Universe
  {
   let &mut Self::Message {ref mut value} = self else { panic!("Wrong data type") };
   value
  }
}

impl Data
{
 pub fn new<V: Default + Into<Self>>() -> Self
    { V::default().into() }
}

pub enum Slot
{
 Plain { data: Data },
 Queue { data: VecDeque<Data> },
}

impl Slot
{
 const PLAIN: u8 = 1;
 const QUEUE: u8 = 2;
}

impl Stored for Slot
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  match &self
    {
    Self::Plain {data} => { writer.u8(Self::PLAIN)?; data.save(writer) },
    Self::Queue {data} => { writer.u8(Self::QUEUE)?; writer.vecdeque(data) },
    }
 }
}

impl Factory for Slot
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  let value = match reader.u8()?
    {
    Self::PLAIN => Self::Plain { data: Data::load(reader)? },
    Self::QUEUE => Self::Queue { data: VecDeque::load(reader)? },
    _ => return Err(Error::new(ErrorKind::InvalidData, "Unknown value"))
    };
  Ok( value )
 }
}

pub trait MakeSlot<S, V>
{
 fn make() -> Self;
}

impl<V> MakeSlot<Plain, V> for Slot where V:Default, V:Into<Data>
{
 fn make() -> Self { Self::Plain { data: Data::new::<V>() } }
}

impl<V> MakeSlot<Queue, V> for Slot
{
 fn make() -> Self { Self::Queue { data: VecDeque::<Data>::new() } }
}

impl<V> PlainAccess<V> for Slot where Data:PlainAccess<V>
{
 fn get(&self) -> &V
 {
  let Self::Plain {data} = self else { panic!("Wrong data type") };
  data.get()
 }
 fn get_mut(&mut self) -> &mut V
 {
  let Self::Plain {data} = self else { panic!("Wrong data type") };
  data.get_mut()
 }
}

impl<V> QueueAccess<V> for Slot where Data:PlainAccess<V>, Data: From<V>, V: TryFrom<Data>
{
 fn push(&mut self, value:V)
 {
  let &mut Self::Queue {ref mut data} = self else { panic!("Wrong data type for push") };
  data.push_back(Data::from(value));
 }

 fn pop(&mut self) -> Option<V>
 {
  let &mut Self::Queue {ref mut data} = self else { panic!("Wrong data type for pop") };
  if let Some(value) = data.pop_front()
      { V::try_from(value).ok() }
   else
      { None }
 }
}

pub struct Register
{
 name: String,
 slot: Slot,
}

impl std::fmt::Debug for Register
{
 fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}", &self.name)  }
}

impl Stored for Register
{
 fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.utf8(&self.name)?;
  self.slot.save(writer)
 }
}

impl Factory for Register
{
 fn load(reader: &mut Reader) -> Result<Self>
 {
  let name = reader.utf8()?;
  let slot = Slot::load(reader)?;
  Ok( Register { name, slot } )
 }
}

#[derive(Default, Debug)]
pub struct File
{
 pub registers: Vec<Register>,
}

impl File
{
 fn version(&self) -> u8 { 1 }

 pub fn load(&mut self, reader: &mut Reader) -> Result<()>
 {
  if reader.u8()? > self.version()
         { return Err(Error::new(ErrorKind::InvalidData, "Unknown control version")); }
  reader.vec(&mut self.registers)
 }

 pub fn save(&self, writer: &mut Writer) -> Result<()>
 {
  writer.u8(self.version())?;
  writer.vec(&self.registers)
 }

 pub fn subnode(node: &String, name: &String) -> String
 {
  if *name == ""
   { return node.clone(); }
  return format!("{node}{name}/");
 }

 pub fn make<S, V>(&mut self, node: &str, name: &str) -> Port where Slot: MakeSlot<S, V>
 {
  let fullname = if name.starts_with("/") { name.into() } else { format!("{node}{name}") };
  for i in 0..self.registers.len()
    {
    if self.registers[i].name == fullname
       { return Port(i); }
    }
  self.registers.push( Register { name: fullname, slot: <Slot as MakeSlot<S, V>>::make() } );
  Port(self.registers.len()-1)
 }

}

impl File
{
 pub fn get<V>(&self, index:Port) -> &V where Slot:PlainAccess<V>
 {
  self.registers[index.0].slot.get()
 }

 pub fn get_mut<V>(&mut self, index:Port) -> &mut V where Slot:PlainAccess<V>
 {
  self.registers[index.0].slot.get_mut()
 }

 pub fn push<V>(&mut self, index:Port, value:V) where Slot:QueueAccess<V>
 {
  self.registers[index.0].slot.push(value);
 }

 pub fn pop<V>(&mut self, index:Port) -> Option<V> where Slot:QueueAccess<V>
 {
  self.registers[index.0].slot.pop()
 }
}
