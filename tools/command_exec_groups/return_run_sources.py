"""`return run`: what the function returns when its command runs for no source, for one of several, or fails."""

GROUP = 'return run sources'

# The body of each function; a `return run` keeps the line after it from running.
BODIES = {
    'five': 'return 5',
    'seven': 'return 7',
    'zero': 'return run return 0',
    'fail': 'return fail',
    'silent': 'scoreboard players add #silent return_run 1',
    'nested': 'return run return run return 5',
    'nested_fail': 'return run return fail',
    'nobody': 'return run execute as @e[tag=return_run_nobody] run return 5',
    'refused': 'return run execute if score #r return_run matches 99 run return 5',
    'kept': 'return run execute if score #r return_run matches 31 run return 6',
    'test': 'return run execute if score #r return_run matches 99',
    'passed_test': 'return run execute if score #r return_run matches 31',
    'counted_test': 'return run execute if entity @e[tag=return_run]',
    'calls_silent': 'return run function return_run:silent',
    'calls_fail': 'return run function return_run:fail',
    'calls_seven': 'return run function return_run:seven',
    'guarded': 'return run execute if function return_run:zero run return 5',
    'each': 'return run execute as @e[tag=return_run] run scoreboard players add #ran return_run 1',
    'each_kept': 'return run execute as @e[tag=return_run] unless entity @s[tag=return_run_one] '
                 'run scoreboard players add #ran return_run 3',
    'each_nested': 'return run execute as @e[tag=return_run] run execute unless entity @s[tag=return_run_one] '
                   'run scoreboard players add #ran return_run 3',
    'each_value': 'return run execute as @e[tag=return_run] run data get entity @s data.n',
    'each_test': 'return run execute as @e[tag=return_run] if entity @s[tag=return_run_one]',
    'each_error': 'return run execute as @e[tag=return_run] run data get entity @s data.missing',
    'missing': 'return run function return_run:nowhere',
    'each_missing': 'return run execute as @e[tag=return_run] run function return_run:nowhere',
    'each_silent': 'return run execute as @e[tag=return_run] run function return_run:silent',
    'each_late': 'return run execute as @e[tag=return_run] run function return_run:late',
    'each_first': 'return run execute as @e[tag=return_run] run function return_run:first_only',
    'each_guarded': 'return run execute as @e[tag=return_run] if function return_run:first_only run return 8',
    'tagged': 'return run function #return_run:all',
    'tagged_silent': 'return run function #return_run:quiet',
}


def functions():
    result = {f'return_run:{name}': f'{line}\nscoreboard players add #after return_run 1\n'
              for name, line in BODIES.items()}
    result['return_run:first_only'] = ('scoreboard players add #ran return_run 1\n'
                                       'execute if entity @s[tag=!return_run_one] run return 9\n')
    result['return_run:late'] = 'scoreboard players add #late return_run 1\nreturn 40\n'
    result['#return_run:all'] = ['return_run:silent', 'return_run:seven', 'return_run:late']
    result['#return_run:quiet'] = ['return_run:silent']
    return result


def cases(cmd, setup):
    at = '6990 200 6990'
    counters = ('#after', '#ran', '#silent', '#late')
    ops = [*setup('/forceload add 6990 6990'), {'op': 'wait_chunks', 'chunks': [[6990 >> 4, 6990 >> 4]]},
           *setup('/scoreboard objectives add return_run dummy',
                  f'/summon marker {at} {{Tags:["return_run","return_run_one"],data:{{n:4}}}}',
                  f'/summon marker {at} {{Tags:["return_run"],data:{{n:9}}}}'),
           cmd('/execute if entity @e[tag=return_run]', expect_result=2)]

    def reset():
        # What a callback that hears nothing leaves behind.
        return setup('/scoreboard players set #r return_run 31', '/scoreboard players set #s return_run 17',
                     *(f'/scoreboard players set {name} return_run 0' for name in counters))

    def counts():
        return [cmd(f'/scoreboard players get {name} return_run') for name in counters]

    for name in [*BODIES, 'late', '#all', '#quiet']:
        function = f'#return_run:{name[1:]}' if name.startswith('#') else f'return_run:{name}'
        ops += [*reset(),
                cmd('/execute store result score #r return_run store success score #s return_run '
                    f'run function {function}'),
                cmd('/scoreboard players get #r return_run'), cmd('/scoreboard players get #s return_run'),
                *counts(), *reset(), cmd(f'/function {function}'), *counts()]
    # A modifier that fails after a fork drops its own source only; before one, it ends the command.
    for sources, target in (('as @e[tag=return_run]', '@s[tag=return_run_one]'),
                            ('as @e[tag=return_run]', '@s[tag=!return_run_one]'),
                            ('as @e[tag=return_run]', '@e[tag=return_run_nobody,limit=1]'),
                            ('as @s', '@e[tag=return_run_nobody,limit=1]')):
        for subcommand in (f'store result entity {target} data.stored int 1', f'at {target}',
                           f'facing entity {target} eyes', f'if data entity {target} data'):
            ops += [*reset(),
                    cmd(f'/execute {sources} {subcommand} run scoreboard players add #ran return_run 1'),
                    cmd('/scoreboard players get #ran return_run')]
    return [*ops, *setup('/kill @e[tag=return_run]', '/scoreboard objectives remove return_run',
                         '/forceload remove 6990 6990')]
