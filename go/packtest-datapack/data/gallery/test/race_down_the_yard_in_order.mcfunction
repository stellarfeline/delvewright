#> The Gallery: race `race/down-the-yard` credits its 1 checkpoint(s) in order over 1 lap(s), is over when its last racer finishes, and starts again from nothing (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rc_down_the_yard
function gallery:race_down_the_yard_start
assert score #ron_down_the_yard dw.sys matches 1
tp @a[tag=dw_pt_rc_down_the_yard,limit=1] 519 65 156
execute as @a[tag=dw_pt_rc_down_the_yard,limit=1] run function gallery:race_down_the_yard_body
assert score @a[tag=dw_pt_rc_down_the_yard,limit=1] dw.rc.down_the_yard matches 1
assert score #r1st_down_the_yard dw.sys matches 1
assert score #ron_down_the_yard dw.sys matches 0
assert score #rfin_down_the_yard dw.sys matches 1
tp @a[tag=dw_pt_rc_down_the_yard,limit=1] 519 65 156
execute as @a[tag=dw_pt_rc_down_the_yard,limit=1] run function gallery:race_down_the_yard_body
assert score @a[tag=dw_pt_rc_down_the_yard,limit=1] dw.rc.down_the_yard matches 1
function gallery:race_down_the_yard_start
assert score #ron_down_the_yard dw.sys matches 1
assert score #rfin_down_the_yard dw.sys matches 0
assert not score @a[tag=dw_pt_rc_down_the_yard,limit=1] dw.rc.down_the_yard matches 0..
function gallery:race_down_the_yard_end
scoreboard players set #rfin_down_the_yard dw.sys 0
scoreboard players set #r1st_down_the_yard dw.sys 0
scoreboard players reset @a[tag=dw_pt_rc_down_the_yard,limit=1] dw.rc.down_the_yard
scoreboard players reset @a[tag=dw_pt_rc_down_the_yard,limit=1] dw.rn.down_the_yard
tag @a[tag=dw_pt_rc_down_the_yard,limit=1] remove dw_rcg_down_the_yard
tp @a[tag=dw_pt_rc_down_the_yard,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rc_down_the_yard,limit=1] remove dw_pt_rc_down_the_yard
