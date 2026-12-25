import yaml
import comms
import arcadia
import values

class SimpleType:
    def __init__(self, name, default):
        self.name = name
        self.default = default

    def make(self, jvalue):
        return jvalue

    def read(self, reader):
        return getattr(reader, self.name)()

    def write(self, writer, value):
        getattr(writer, self.name)(value)

class CommonType:
    def __init__(self, name, metastr, aclass):
        self.name = name
        self.aclass = aclass
        self.metastr = metastr

    def make(self, jvalue):
        return self.aclass.make_from(self.metastr, jvalue)

    def read(self, reader):
        return self.aclass.load(reader)

    def write(self, writer, value):
        return value.save(writer)

class ArrayType:
    def __init__(self, name, itemtype):
        self.name = name
        self.default = []
        self.itemtype = itemtype

    def read(self, reader):
        result = []
        reader.array(result, self.itemtype.read)
        return result

    def write(self, writer, value):
        writer.array(value, self.itemtype.read)

class Member:
    def __init__(self):
        self.kind = None
        self.name = ''

    @classmethod
    def load(cls, jm, structure):
        m = cls()
        m.kind = structure.get_kind(jm['type'])
        m.name = jm['name']
        return m

class UnitBuilder:
    def __init__(self, structure, control):
        self.structure = structure
        self.control = control

class Compound:
    def __init__(self):
        pass

    def make(self, junitdef, builder, node):
        subnode = make_subnode(node, junitdef['node'])
        for ju in junitdef['units']:
            builder.structure.make_unit(ju, builder, subnode)

    @classmethod
    def load(cls, junit, structure):
        unit = cls()
        unit.id = junit['id']
        unit.name = junit['name']
        return unit

def make_subnode(node, name):
    if name[0] == '/':
        return name
    return node + "/" + name

class Port:
    def __init__(self):
        self.name = ''
        self.slot = None

    @classmethod
    def load(cls, jp, structure):
        p = cls()
        p.name = jp['name']
        p.slot = Slot.load(jp, structure)
        return p

    @classmethod
    def create(cls, structure, name, slot, atype):
        p = cls()
        p.name = name
        p.slot = Slot.create(structure, slot, atype)
        return p

    def make(self, node):
        return self.slot.make(node, self.name)

    def make(self, register, node):
        fqn = make_subnode(node, self.name)
        if not register.has_value(fqn):
            register.append( self.slot.make(node, self.name) )
        return register.get_port(fqn)

class Unit:
    def __init__(self):
        self.id = 0
        self.version = 1
        self.name = ''
        self.members = []
        self.ports = []

    @classmethod
    def load(cls, junit, structure):
        if junit['name'] == 'Compound':
            return Compound.load(junit, structure)
        unit = cls()
        unit.id = junit['id']
        unit.name = junit['name']
        for jm in junit['data']:
            unit.members.append( Member.load(jm, structure) )
        if 'ports' in junit:
            for jp in junit['ports']:
                unit.ports.append( Port.load(jp, structure) )
        return unit

    def make(self, junitdef, builder, node):
        unit = arcadia.Unit(self)
        for m in self.members:
            for jm in junitdef['data']:
                if jm['name'] == m.name:
                    setattr(unit, m.name, m.kind.make(jm['value']))
        for port in self.ports:
            unit.ports.append( port.make(builder.control.register, node) )
        builder.control.units.append(unit)

    def read(self, reader):
        if self.version != reader.u8():
            raise Exception(f'Wrong version of unit {self.id}')
        unit = arcadia.Unit(self)
        for m in self.members:
            setattr(unit, m.name, m.kind.read(reader) )
        for p in self.ports:
            unit.ports.append( reader.port() )
        return unit

    def write(self, unit, writer):
        writer.u16(self.id)
        writer.u8(self.version)
        for m in self.members:
            m.kind.write(writer, getattr(unit, m.name))
        for p in unit.ports:
            writer.port(p)

class Variant:
    def __init__(self):
        self.name = None
        self.type = None
        self.id = None
        self.parameters = []

    @classmethod
    def load(cls, jvariant, structure):
        var = cls()
        var.name = jvariant['type']
        var.id = jvariant['id']
        for jp in jvariant['parameters']:
            var.parameters.append( Member.load(jp, structure) )
        return var

    def read(self, reader):
        message = comms.Message(self)
        for p in self.parameters:
            setattr(message, p.name, p.kind.read(reader) )
        return message

    def write(self, message, writer):
        writer.u8(self.type.version)
        writer.u8(self.id)
        for p in self.parameters:
            p.kind.write(writer, getattr(message, p.name))

    def present(self, message):
        return f'#{self.name}' + '{' + ', '.join(map(lambda x: str(getattr(message, x.name)), self.parameters)) + '}'

class MessageType:
    def __init__(self):
        self.version = 1
        self.name = None
        self.message = None
        self.variants = {}

    @classmethod
    def load(cls, jmessage, structure):
        message = cls()
        message.message = jmessage['message']
        message.name = 'Message.' + message.message
        for jvar in jmessage['variants']:
            var = Variant.load(jvar, structure)
            var.type = message
            message.variants[var.id] = var
        return message

    def read(self, reader):
        if self.version != reader.u8():
            raise Exception(f'Wrong version of message {self.name}')
        return self.variants[reader.u8()].read(reader)

class Slot:
    def __init__(self):
        self.kind = None
        self.access = 'value'

    @classmethod
    def load(cls, jp, structure):
        s = cls()
        s.kind = structure.get_value_type(jp['type'])
        if 'slot' in jp:
            s.access = jp['slot']
        return s

    @classmethod
    def create(cls, structure, access, atype):
        s = cls()
        s.kind = structure.get_value_type(atype)
        s.access = access
        return s

    def make(self, node, name):
        if self.access == 'value':
            default = self.kind.default()
        elif self.access == 'queue':
            default = []
        else:
            raise Exception(f"Unknown slot type {self.access}")
        return arcadia.Value(self, make_subnode(node, name), default)

    @classmethod
    def read(cls, structure, reader, name):
        s = cls()
        s.access = {1:'value', 2:'queue'}[reader.u8()]
        if s.access == 'value':
            s.kind = structure.valueids[reader.u8()]
            value = s.kind.read(reader, name)
            value.meta = s
        elif s.access == 'queue':
            value = arcadia.Value(s, name, [])
            reader.array(value.value, lambda x: structure.valueids[reader.u8()].read(reader, name) )
        return value

    def write(self, writer, value):
        writer.utf8(value.name)
        if self.access == 'value':
            writer.u8(1)
            self.kind.write(writer, value)
        elif self.access == 'queue':
            writer.u8(2)
            writer.array(value.value, arcadia.Value.save)
        else:
            raise Exception("Unknown slot type")

class ValueType:
    def __init__(self):
        self.id = 0
        self.kind = None

    @classmethod
    def load(cls, jv, structure):
        v = cls()
        v.id = jv['id']
        v.kind = structure.get_kind(jv['type'])
        return v

    def default(self):
        return self.kind.default

    def make(self, name):
        return arcadia.Value(self, name, self.kind.default)

    def read(self, reader, name):
        return arcadia.Value(self, name, self.kind.read(reader))

    def write(self, writer, value):
        writer.u8(self.id)
        self.kind.write(writer, value.value)

class Structure:
    def __init__(self):
        self.kinds = { 'u32':SimpleType('u32', 0), 'u64':SimpleType('u64', 0), 'f32':SimpleType('f32', 0.0), 'bool':SimpleType('bool', False),
                       'Seed':CommonType('Seed', self, arcadia.Seed), 'Sampler':CommonType('Sampler', self, arcadia.Sampler),
                       'blueprint': CommonType('Blueprint', self, arcadia.BluePrint), 'Asset':CommonType('Asset', self, values.Asset) }
        self.unitids = {}
        self.unitnames = {}
        self.valueids = {}
        self.valuetypes = {}
        self.messages = {}

    def get_kind(self, typename):
        return self.kinds[typename]

    def get_unit(self, unitname):
        return self.unitnames[unitname]

    def get_value_type(self, typename):
        return self.valuetypes[typename]

    def load(self, jstr):
        for jmessage in jstr['interfaces']:
            message = MessageType.load(jmessage, self)
            self.messages[message.message] = message
            self.kinds[message.name] = message
        for jvalue in jstr['values']:
            value = ValueType.load(jvalue, self)
            self.valueids[value.id] = value
            self.valuetypes[value.kind.name] = value
        for junit in jstr['units']:
            unit = Unit.load(junit, self)
            self.unitids[unit.id] = unit
            self.unitnames[unit.name] = unit

    def make(self, jcontrol, control):
        builder = UnitBuilder(self, control)
        for junit in jcontrol['units']:
            self.make_unit(junit, builder, "")

    def make_unit(self, junitdef, builder, node):
        self.unitnames[ junitdef['type'] ].make(junitdef, builder, node)

    def read_unit(self, reader):
        return self.unitids[reader.u16()].read(reader)

    def read_value(self, reader):
        name = reader.utf8()
        return Slot.read(self, reader, name)

def load(filename):
    with open(filename) as strfile:
        structure = Structure()
        ystr = yaml.load(strfile, Loader=yaml.Loader)
        structure.load(ystr)
        return structure
