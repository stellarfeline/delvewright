#> The Gallery: race `race/up-the-lane` credits its 1 checkpoint(s) in order over 1 lap(s), is over when its last racer finishes, and starts again from nothing (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rc_up_the_lane
function gallery:race_up_the_lane_start
assert score #ron_up_the_lane dw.sys matches 1
tp @a[tag=dw_pt_rc_up_the_lane,limit=1] 514 65 133
execute as @a[tag=dw_pt_rc_up_the_lane,limit=1] run function gallery:race_up_the_lane_body
assert score @a[tag=dw_pt_rc_up_the_lane,limit=1] dw.rc.up_the_lane matches 1
assert score #r1st_up_the_lane dw.sys matches 1
assert score #ron_up_the_lane dw.sys matches 0
assert score #rfin_up_the_lane dw.sys matches 1
tp @a[tag=dw_pt_rc_up_the_lane,limit=1] 514 65 133
execute as @a[tag=dw_pt_rc_up_the_lane,limit=1] run function gallery:race_up_the_lane_body
assert score @a[tag=dw_pt_rc_up_the_lane,limit=1] dw.rc.up_the_lane matches 1
function gallery:race_up_the_lane_start
assert score #ron_up_the_lane dw.sys matches 1
assert score #rfin_up_the_lane dw.sys matches 0
assert not score @a[tag=dw_pt_rc_up_the_lane,limit=1] dw.rc.up_the_lane matches 0..
function gallery:race_up_the_lane_end
scoreboard players set #rfin_up_the_lane dw.sys 0
scoreboard players set #r1st_up_the_lane dw.sys 0
scoreboard players reset @a[tag=dw_pt_rc_up_the_lane,limit=1] dw.rc.up_the_lane
scoreboard players reset @a[tag=dw_pt_rc_up_the_lane,limit=1] dw.rn.up_the_lane
tag @a[tag=dw_pt_rc_up_the_lane,limit=1] remove dw_rcg_up_the_lane
tp @a[tag=dw_pt_rc_up_the_lane,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rc_up_the_lane,limit=1] remove dw_pt_rc_up_the_lane
