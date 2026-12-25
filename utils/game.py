import arcadia
import values
import storage

class Game:
    def __init__(self):
        self.participants = []

    @classmethod
    def load(cls, reader):
        game = cls()
        if reader.u8() != 1:
            raise Exception('Unknown version of Game')
        game.id = storage.read_id(reader)
        game.waiting = values.Countdown.load(reader)
        game.ante = values.Asset.load(reader)
        game.winner = values.Asset.load(reader)
        game.loser = values.Asset.load(reader)
        reader.array(game.participants, storage.read_id)
        return game

    def save(self, writer):
        writer.u8(1)
        storage.write_id(self.id, writer)
        self.waiting.save(writer)
        self.ante.save(writer)
        self.winner.save(writer)
        self.loser.save(writer)
        writer.array(self.participants, storage.write_id)

class Manager:
    def __init__(self):
        self.games = []

    @classmethod
    def make(cls, jgamer):
        manager = cls()
        manager.ante = arcadia.Sampler.make(jgamer['ante'])
        manager.winner = arcadia.Sampler.make(jgamer['winner'])
        manager.loser = arcadia.Sampler.make(jgamer['loser'])
        manager.scheduler = values.IntervalScheduler.make(jgamer['scheduler'])
        return manager

    @classmethod
    def load(cls, reader):
        manager = cls()
        manager.ante = arcadia.Sampler.load(reader)
        manager.winner = arcadia.Sampler.load(reader)
        manager.loser = arcadia.Sampler.load(reader)
        manager.scheduler = values.IntervalScheduler.load(reader)
        reader.array(manager.games, Game.load)
        print(len(manager.games))
        return manager

    def save(self, writer):
        self.ante.save(writer)
        self.winner.save(writer)
        self.loser.save(writer)
        self.scheduler.save(writer)
        writer.array(self.games, Game.save)

