"""Verify the writer's snapshots from disk, including dropped items."""

import struct
import sys
from pathlib import Path

repo, snapshots = map(Path, sys.argv[1:])
sys.path.insert(0, str(repo.resolve() / 'tools'))
import world_entities as we


def read_snapshot(stage):
    seen = []
    for path in sorted((snapshots / stage / 'entities').glob('r.*.*.mca')):
        for root in we.chunks(path):
            _, entities = we.wp.field(root, 'Entities')
            for tag in entities[2]:
                facts = []
                we.walk(tag, facts)
                for entity in facts:
                    seen.append((path.name, entity['kind'], entity['uuid']))
                if facts[0]['kind'] == 'item':
                    _, stack = we.wp.field(tag, 'Item')
                    assert we.string(we.wp.field(stack, 'id')[1]) == 'minecraft:diamond_sword'
                    assert struct.unpack('>i', we.wp.field(stack, 'count')[1]) == (1,)
                    _, pos = we.wp.field(tag, 'Pos')
                    assert struct.unpack('>d', pos[2][0])[0] == (512.5 if stage == 'retried' else 0.5)
    return sorted(seen)


source, dest = 'r.0.0.mca', 'r.1.0.mca'
for stage in ('before', 'after-move', 'blocked', 'blocked-again', 'retried'):
    location = dest if stage == 'retried' else source
    expected = [(location, 'item', '00000001-00000002-00000003-0000002c')]
    if stage not in ('before', 'after-move'):
        expected.append((source, 'cow', '00000001-00000002-00000003-0000002d'))
    actual = read_snapshot(stage)
    assert actual == sorted(expected), (stage, actual)
    print(f'{stage}: 1 diamond sword in {location}, {len(actual) - 1} cow in {source}')
