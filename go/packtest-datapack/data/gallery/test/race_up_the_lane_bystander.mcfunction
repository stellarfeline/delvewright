#> The Gallery: race `race/up-the-lane` is over when the member who started it finishes, though another present member never started (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rb_up_the_lane
dummy dwrcb1 spawn
tp @a[name=dwrcb1,limit=1] 514 70 133
function gallery:race_up_the_lane_start
tp @a[tag=dw_pt_rb_up_the_lane,limit=1] 514 65 133
execute as @a[name=dwrcb1,limit=1] run function gallery:race_up_the_lane_body
execute as @a[tag=dw_pt_rb_up_the_lane,limit=1] run function gallery:race_up_the_lane_body
assert score @a[tag=dw_pt_rb_up_the_lane,limit=1] dw.rc.up_the_lane matches 1
assert score @a[name=dwrcb1,limit=1] dw.rc.up_the_lane matches 0
assert score #ron_up_the_lane dw.sys matches 0
assert score #rfin_up_the_lane dw.sys matches 1
function gallery:race_up_the_lane_end
scoreboard players set #rfin_up_the_lane dw.sys 0
scoreboard players set #r1st_up_the_lane dw.sys 0
scoreboard players reset @a[tag=dw_pt_rb_up_the_lane,limit=1] dw.rc.up_the_lane
scoreboard players reset @a[tag=dw_pt_rb_up_the_lane,limit=1] dw.rn.up_the_lane
tag @a[tag=dw_pt_rb_up_the_lane,limit=1] remove dw_rcg_up_the_lane
tp @a[tag=dw_pt_rb_up_the_lane,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rb_up_the_lane,limit=1] remove dw_pt_rb_up_the_lane
scoreboard players reset @a[name=dwrcb1,limit=1] dw.rc.up_the_lane
scoreboard players reset @a[name=dwrcb1,limit=1] dw.rn.up_the_lane
dummy dwrcb1 leave
