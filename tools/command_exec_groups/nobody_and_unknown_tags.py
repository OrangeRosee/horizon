"""Commands that take an argument naming nothing: `/bossbar set players` with a selector that finds nobody,
and `/schedule function` with a function or a tag that doesn't exist."""

GROUP = 'nobody and unknown tags'


def cases(cmd, setup):
    ops = [cmd('/bossbar add horizon:nobody "Nobody"'), cmd('/bossbar set horizon:nobody players @s')]
    for targets in (' @a[tag=horizon_nobody]', ' @a[tag=horizon_nobody]', ' @s', ' Nobody_Online', ''):
        ops += [cmd(f'/bossbar set horizon:nobody players{targets}'), cmd('/bossbar get horizon:nobody players')]
    ops += [cmd('/bossbar remove horizon:nobody')]
    for function in ('#horizon:unknown', 'horizon:unknown'):
        for time in ('1t', '0t', '1t append', '0t append', '1t replace'):
            ops += [cmd(f'/schedule function {function} {time}')]
        ops += [cmd('/schedule clear horizon:unknown')]
    return ops
