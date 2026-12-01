#> The Gallery: race `race/round-the-paddock` is over when the member who started it finishes, though another present member never started (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rb_round_the_paddock
dummy dwrcb2 spawn
tp @a[name=dwrcb2,limit=1] 518 70 134
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_rb_round_the_paddock,limit=1] dw.bd.hall_race
function gallery:race_round_the_paddock_start
tp @a[tag=dw_pt_rb_round_the_paddock,limit=1] 518 65 134
execute as @a[name=dwrcb2,limit=1] run function gallery:race_round_the_paddock_body
execute as @a[tag=dw_pt_rb_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
tp @a[tag=dw_pt_rb_round_the_paddock,limit=1] 517 65 135
execute as @a[name=dwrcb2,limit=1] run function gallery:race_round_the_paddock_body
execute as @a[tag=dw_pt_rb_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
tp @a[tag=dw_pt_rb_round_the_paddock,limit=1] 518 65 134
execute as @a[name=dwrcb2,limit=1] run function gallery:race_round_the_paddock_body
execute as @a[tag=dw_pt_rb_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
tp @a[tag=dw_pt_rb_round_the_paddock,limit=1] 517 65 135
execute as @a[name=dwrcb2,limit=1] run function gallery:race_round_the_paddock_body
execute as @a[tag=dw_pt_rb_round_the_paddock,limit=1] run function gallery:race_round_the_paddock_body
assert score @a[tag=dw_pt_rb_round_the_paddock,limit=1] dw.rc.round_the_paddock matches 4
assert score @a[name=dwrcb2,limit=1] dw.rc.round_the_paddock matches 0
assert score #ron_round_the_paddock dw.sys matches 0
assert score #rfin_round_the_paddock dw.sys matches 1
function gallery:race_round_the_paddock_end
scoreboard players set #rfin_round_the_paddock dw.sys 0
scoreboard players set #r1st_round_the_paddock dw.sys 0
scoreboard players reset @a[tag=dw_pt_rb_round_the_paddock,limit=1] dw.rc.round_the_paddock
scoreboard players reset @a[tag=dw_pt_rb_round_the_paddock,limit=1] dw.rn.round_the_paddock
scoreboard players reset #bp_hall_race dw.sys
scoreboard players reset @a[tag=dw_pt_rb_round_the_paddock,limit=1] dw.bd.hall_race
tag @a[tag=dw_pt_rb_round_the_paddock,limit=1] remove dw_rcg_round_the_paddock
tp @a[tag=dw_pt_rb_round_the_paddock,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rb_round_the_paddock,limit=1] remove dw_pt_rb_round_the_paddock
scoreboard players reset @a[name=dwrcb2,limit=1] dw.rc.round_the_paddock
scoreboard players reset @a[name=dwrcb2,limit=1] dw.rn.round_the_paddock
dummy dwrcb2 leave
