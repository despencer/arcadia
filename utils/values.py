class Countdown:
    @classmethod
    def load(cls, reader):
        cd = cls()
        cd.ticks = reader.u32()
        return cd

    def save(self, writer):
        writer.u32(self.ticks)

class Asset:
    @classmethod
    def load(cls, reader):
        asset = cls()
        asset.credits = reader.u32()
        return asset

    def save(self, writer):
        writer.u32(self.credits)