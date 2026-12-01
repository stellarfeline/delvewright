#> The Gallery: race `race/round-the-paddock` credits its 2 checkpoint(s) in order over 2 lap(s), is over when its last racer finishes, and starts again from nothing (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rc_round_the_paddock
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.bd.hall_race
function gallery:race_round_the_paddock_start
assert score #ron_round_the_paddock dw.sys matches 1
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] 518 65 134
execute as @a[tag=dw_pt_rc_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 1
assert score #ron_round_the_paddock dw.sys matches 1
assert score #rfin_round_the_paddock dw.sys matches 0
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] 517 65 135
execute as @a[tag=dw_pt_rc_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 2
assert score #ron_round_the_paddock dw.sys matches 1
assert score #rfin_round_the_paddock dw.sys matches 0
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] 518 65 134
execute as @a[tag=dw_pt_rc_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 3
assert score #ron_round_the_paddock dw.sys matches 1
assert score #rfin_round_the_paddock dw.sys matches 0
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] 517 65 135
execute as @a[tag=dw_pt_rc_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 4
assert score #r1st_round_the_paddock dw.sys matches 1
assert score #ron_round_the_paddock dw.sys matches 0
assert score #rfin_round_the_paddock dw.sys matches 1
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.bd.hall_race matches 5
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] 518 65 134
execute as @a[tag=dw_pt_rc_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 4
function gallery:race_round_the_paddock_start
assert score #ron_round_the_paddock dw.sys matches 1
assert score #rfin_round_the_paddock dw.sys matches 0
assert not score @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 0..
function gallery:race_round_the_paddock_end
scoreboard players set #rfin_round_the_paddock dw.sys 0
scoreboard players set #r1st_round_the_paddock dw.sys 0
scoreboard players reset @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rc.round_the_paddock
scoreboard players reset @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.rn.round_the_paddock
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_rc_round_the_paddock,limit=1] dw.bd.hall_race
tag @a[tag=dw_pt_rc_round_the_paddock,limit=1] remove dw_rcg_round_the_paddock
tp @a[tag=dw_pt_rc_round_the_paddock,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rc_round_the_paddock,limit=1] remove dw_pt_rc_round_the_paddock
