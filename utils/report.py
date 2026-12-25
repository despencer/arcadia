#!/usr/bin/env python

import arcadia

def values(actor):
    return "values: " + ', '.join(map(str, actor.control.register.values))

def unit_params(unit):
    return f'${unit.meta.id}/{unit.meta.name}:['+ ', '.join(map(lambda x: str(getattr(unit, x.name))  , unit.meta.members))  +']'

def params(actor):
    return "units: "+ ', '.join(map(unit_params, actor.control.units))

def messages(alist):
    return "[" + ', '.join(map(str, alist)) + "]"

def gamer(gamer):
    return f'ante:{gamer.ante}, winner:{gamer.winner}, loser:{gamer.loser}, schedule: {gamer.scheduler}, {len(gamer.games)} games'

def game(game):
    return f'#{game.id} {game.ante}/{game.winner}/{game.loser} Players:[' + ', '.join(map(str, game.participants)) + ']'

rectype = {1: "UNI", 2:"CMN", 3:"RLM", 4:"WRD", 5:"ACT", 6:"GAM"}

def report(uni):
    print(f'Uni #{uni.id} at tick {uni.timetick}, billing {uni.commune.billing}, {len(uni.commune.actors)} actors, commune #{uni.commune.id}, realm #{uni.realm.id}')
    print(f'Communication Hub, lastid:{uni.commhub.lastseqid} :')
    for r in uni.commhub.receivers.values():
        print(f'   #{r.receiver.id} {rectype[r.receiver.kind]} {messages(r.messages)}')
    for w in uni.realm.worlds:
        print(f'World #{w.id}, production {w.production}\n   Games: {gamer(w.gamer)}')
        for g in w.gamer.games:
            print(f'       {game(g)}')
    for a in uni.commune.actors:
        rep = f'Actor #{a.id}, credits {a.credits} at #{a.home} in #{a.commune}\n  {values(a)}\n  {params(a)}\n'
        print(rep)

def main():
    import argparse

    parser = argparse.ArgumentParser(description="Arcadia Universe status report")
    parser.add_argument("filename", type=str, help="File to load")
    args = parser.parse_args()

    with open(args.filename, 'rb') as f:
        uni = arcadia.load(f)
        report(uni)

if __name__ == "__main__":
    main()
