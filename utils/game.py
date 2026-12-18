import arcadia

class Manager:
    def __init__(self):
        self.ante = arcadia.Sampler()
        self.winner = arcadia.Sampler()
        self.loser = arcadia.Sampler()

    @classmethod
    def make(cls, jgamer):
        manager = cls()
        manager.ante = arcadia.Sampler.make(jgamer['ante'])
        manager.winner = arcadia.Sampler.make(jgamer['winner'])
        manager.loser = arcadia.Sampler.make(jgamer['loser'])
        return manager

    @classmethod
    def load(cls, reader):
        manager = cls()
        manager.ante.load(reader)
        manager.winner.load(reader)
        manager.loser.load(reader)
        return manager

    def save(self, writer):
        self.ante.save(writer)
        self.winner.save(writer)
        self.loser.save(writer)


