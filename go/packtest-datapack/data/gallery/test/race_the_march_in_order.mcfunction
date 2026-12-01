#> The Gallery: race `race/the-march` credits its 1 checkpoint(s) in order over 1 lap(s), is over when its last racer finishes, and starts again from nothing (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rc_the_march
function gallery:race_the_march_start
assert score #ron_the_march dw.sys matches 1
tp @a[tag=dw_pt_rc_the_march,limit=1] 17 67 27
execute as @a[tag=dw_pt_rc_the_march,limit=1] run function gallery:race_the_march_body
assert score @a[tag=dw_pt_rc_the_march,limit=1] dw.rc.the_march matches 1
assert score #r1st_the_march dw.sys matches 1
assert score #ron_the_march dw.sys matches 0
assert score #rfin_the_march dw.sys matches 1
tp @a[tag=dw_pt_rc_the_march,limit=1] 17 67 27
execute as @a[tag=dw_pt_rc_the_march,limit=1] run function gallery:race_the_march_body
assert score @a[tag=dw_pt_rc_the_march,limit=1] dw.rc.the_march matches 1
function gallery:race_the_march_start
assert score #ron_the_march dw.sys matches 1
assert score #rfin_the_march dw.sys matches 0
assert not score @a[tag=dw_pt_rc_the_march,limit=1] dw.rc.the_march matches 0..
function gallery:race_the_march_end
scoreboard players set #rfin_the_march dw.sys 0
scoreboard players set #r1st_the_march dw.sys 0
scoreboard players reset @a[tag=dw_pt_rc_the_march,limit=1] dw.rc.the_march
scoreboard players reset @a[tag=dw_pt_rc_the_march,limit=1] dw.rn.the_march
tag @a[tag=dw_pt_rc_the_march,limit=1] remove dw_rcg_the_march
tp @a[tag=dw_pt_rc_the_march,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rc_the_march,limit=1] remove dw_pt_rc_the_march
