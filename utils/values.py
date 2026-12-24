class Countdown:
    @classmethod
    def make(cls, value):
        cd = cls()
        cd.ticks = value
        return cd

    @classmethod
    def load(cls, reader):
        cd = cls()
        cd.ticks = reader.u32()
        return cd

    def save(self, writer):
        writer.u32(self.ticks)

class IntervalScheduler:
    @classmethod
    def make(cls, jsch):
        sch = cls()
        sch.period = jsch
        sch.timer = Countdown.make(jsch)
        return sch

    @classmethod
    def load(cls, reader):
        sch = cls()
        sch.period = reader.u32()
        sch.timer = Countdown.load(reader)
        return sch

    def save(self, writer):
        writer.u32(self.period)
        self.timer.save(writer)

    def __repr__(self):
        return f'{self.timer.ticks}/{self.period}'

class Asset:
    @classmethod
    def load(cls, reader):
        asset = cls()
        asset.credits = reader.u32()
        return asset

    def save(self, writer):
        writer.u32(self.credits)

    def __repr__(self):
        return str(self.credits)