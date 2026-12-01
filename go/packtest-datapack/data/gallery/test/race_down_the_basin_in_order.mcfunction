#> The Gallery: race `race/down-the-basin` credits its 1 checkpoint(s) in order over 1 lap(s), is over when its last racer finishes, and starts again from nothing (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rc_down_the_basin
function gallery:race_down_the_basin_start
assert score #ron_down_the_basin dw.sys matches 1
tp @a[tag=dw_pt_rc_down_the_basin,limit=1] 519 65 144
execute as @a[tag=dw_pt_rc_down_the_basin,limit=1] run function gallery:race_down_the_basin_body
assert score @a[tag=dw_pt_rc_down_the_basin,limit=1] dw.rc.down_the_basin matches 1
assert score #r1st_down_the_basin dw.sys matches 1
assert score #ron_down_the_basin dw.sys matches 0
assert score #rfin_down_the_basin dw.sys matches 1
tp @a[tag=dw_pt_rc_down_the_basin,limit=1] 519 65 144
execute as @a[tag=dw_pt_rc_down_the_basin,limit=1] run function gallery:race_down_the_basin_body
assert score @a[tag=dw_pt_rc_down_the_basin,limit=1] dw.rc.down_the_basin matches 1
function gallery:race_down_the_basin_start
assert score #ron_down_the_basin dw.sys matches 1
assert score #rfin_down_the_basin dw.sys matches 0
assert not score @a[tag=dw_pt_rc_down_the_basin,limit=1] dw.rc.down_the_basin matches 0..
function gallery:race_down_the_basin_end
scoreboard players set #rfin_down_the_basin dw.sys 0
scoreboard players set #r1st_down_the_basin dw.sys 0
scoreboard players reset @a[tag=dw_pt_rc_down_the_basin,limit=1] dw.rc.down_the_basin
scoreboard players reset @a[tag=dw_pt_rc_down_the_basin,limit=1] dw.rn.down_the_basin
tag @a[tag=dw_pt_rc_down_the_basin,limit=1] remove dw_rcg_down_the_basin
tp @a[tag=dw_pt_rc_down_the_basin,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rc_down_the_basin,limit=1] remove dw_pt_rc_down_the_basin
