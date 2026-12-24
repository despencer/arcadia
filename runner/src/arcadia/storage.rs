use std::collections::{VecDeque, BTreeMap};
use std::io::{Result, Read, Write, Error, ErrorKind};
use byteorder::{ReadBytesExt, WriteBytesExt, LittleEndian};
use crate::arcadia::register::Port;

pub trait Stored
{
 fn save(&self, writer: &mut Writer) -> Result<()>;
}

pub trait Factory where Self:Sized
{
 fn load(reader: &mut Reader) -> Result<Self>;
}

pub struct Reader<'a>
{
 position: u64,
 source: &'a mut dyn Read,
}

#[allow(dead_code)]
impl<'a> Reader<'a>
{
 pub fn new(source: &'a mut dyn Read) -> Self
 {
  Reader { source, position: 0 }
 }
 pub fn stream_position(&mut self) -> Result<u64>
 {
  Ok(self.position)
 }
 pub fn bool(&mut self) -> Result<bool>
 {
  Ok( (self.u8()?) != 0 )
 }
 pub fn u8(&mut self) -> Result<u8>
 {
  self.position += 1;
  self.source.read_u8()
 }
 pub fn u16(&mut self) -> Result<u16>
 {
  self.position += 2;
  self.source.read_u16::<LittleEndian>()
 }
 pub fn u32(&mut self) -> Result<u32>
 {
  self.position += 4;
  self.source.read_u32::<LittleEndian>()
 }
 pub fn u64(&mut self) -> Result<u64>
 {
  self.position += 8;
  self.source.read_u64::<LittleEndian>()
 }
 pub fn f32(&mut self) -> Result<f32>
 {
  self.position += 4;
  self.source.read_f32::<LittleEndian>()
 }
 pub fn port(&mut self) -> Result<Port>
 {
  Ok( Port(self.u8()? as usize) )
 }
 pub fn count(&mut self) -> Result<usize>
 {
  Ok( self.u32()? as usize )
 }
 pub fn utf8(&mut self) -> Result<String>
 {
  let size = self.u16()? as usize;
  let mut buf = vec![0u8; size];
  self.position += size as u64;
  self.source.read_exact(&mut buf)?;
  String::from_utf8(buf).map_err(|e| Error::new(ErrorKind::InvalidData, e))
 }
 pub fn vecdeque<T:Factory>(&mut self, value: &mut VecDeque<T>) -> Result<()>
 {
  value.clear();
  for _ in 0..self.count()?
    { value.push_back( T::load(self)? ); }
  Ok(())
 }
 pub fn btreemap<K:Factory + std::cmp::Ord, V:Factory>(&mut self, value: &mut BTreeMap<K,V>) -> Result<()>
 {
  value.clear();
  for _ in 0..self.count()?
    { value.insert( K::load(self)?, V::load(self)? ); }
  Ok(())
 }
 pub fn vec<T:Factory>(&mut self, value: &mut Vec<T>) -> Result<()>
 {
  value.clear();
  for _ in 0..self.count()?
    { value.push( T::load(self)? ); }
  Ok(())
 }
}

pub struct Writer<'a>
{
 position: u64,
 target: &'a mut dyn Write
}

#[allow(dead_code)]
impl<'a> Writer<'a>
{
 pub fn new(target: &'a mut dyn Write) -> Self
 {
  Writer { target, position: 0 }
 }
 pub fn stream_position(&mut self) -> Result<u64>
 {
  Ok(self.position)
 }
 pub fn bool(&mut self, value: bool) -> Result<()>
 {
  self.u8(value as u8)
 }
 pub fn u8(&mut self, value: u8) -> Result<()>
 {
  self.position += 1;
  self.target.write_u8(value)
 }
 pub fn u16(&mut self, value: u16) -> Result<()>
 {
  self.position += 2;
  self.target.write_u16::<LittleEndian>(value)
 }
 pub fn u32(&mut self, value: u32) -> Result<()>
 {
  self.position += 4;
  self.target.write_u32::<LittleEndian>(value)
 }
 pub fn u64(&mut self, value: u64) -> Result<()>
 {
  self.position += 8;
  self.target.write_u64::<LittleEndian>(value)
 }
 pub fn f32(&mut self, value: f32) -> Result<()>
 {
  self.position += 4;
  self.target.write_f32::<LittleEndian>(value)
 }
 pub fn port(&mut self, value: Port) -> Result<()>
 {
  self.u8(value.0 as u8)
 }
 pub fn count(&mut self, value: usize) -> Result<()>
 {
  self.u32(value as u32)
 }
 pub fn utf8(&mut self, value: &String) -> Result<()>
 {
  let buf = value.as_bytes();
  self.u16( buf.len() as u16)?;
  self.position += buf.len() as u64;
  self.target.write_all(buf)
 }
 pub fn vecdeque<T:Stored>(&mut self, value: &VecDeque<T>) -> Result<()>
 {
  self.count(value.len())?;
  for item in value.iter()
     { item.save(self)?; }
  Ok(())
 }
 pub fn vec<T:Stored>(&mut self, value: &Vec<T>) -> Result<()>
 {
  self.count(value.len())?;
  for item in value.iter()
     { item.save(self)?; }
  Ok(())
 }
 pub fn btreemap<K:Stored, V:Stored>(&mut self, map: &BTreeMap<K,V>) -> Result<()>
 {
  self.count(map.len())?;
  for (key, value) in map.iter()
     { key.save(self)?; value.save(self)?; }
  Ok(())
 }
}

impl Factory for u64
{
 fn load(reader: &mut Reader) -> Result<Self>
  { reader.u64() }
}

impl Stored for u64
{
 fn save(&self, writer: &mut Writer) -> Result<()>
  { writer.u64(*self) }
}

impl<T:Factory> Factory for Vec<T>
{
 fn load(reader: &mut Reader) -> Result<Self>
   {
   let mut v = Vec::<T>::new();
   reader.vec(&mut v)?;
   Ok(v)
   }
}

impl<T:Factory> Factory for VecDeque<T>
{
 fn load(reader: &mut Reader) -> Result<Self>
   {
   let mut q = VecDeque::<T>::new();
   reader.vecdeque(&mut q)?;
   Ok(q)
   }
}