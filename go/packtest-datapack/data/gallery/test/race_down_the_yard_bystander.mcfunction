#> The Gallery: race `race/down-the-yard` is over when the member who started it finishes, though another present member never started (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rb_down_the_yard
dummy dwrcb4 spawn
tp @a[name=dwrcb4,limit=1] 519 70 156
function gallery:race_down_the_yard_start
tp @a[tag=dw_pt_rb_down_the_yard,limit=1] 519 65 156
execute as @a[name=dwrcb4,limit=1] run function gallery:race_down_the_yard_body
execute as @a[tag=dw_pt_rb_down_the_yard,limit=1] run function gallery:race_down_the_yard_body
assert score @a[tag=dw_pt_rb_down_the_yard,limit=1] dw.rc.down_the_yard matches 1
assert score @a[name=dwrcb4,limit=1] dw.rc.down_the_yard matches 0
assert score #ron_down_the_yard dw.sys matches 0
assert score #rfin_down_the_yard dw.sys matches 1
function gallery:race_down_the_yard_end
scoreboard players set #rfin_down_the_yard dw.sys 0
scoreboard players set #r1st_down_the_yard dw.sys 0
scoreboard players reset @a[tag=dw_pt_rb_down_the_yard,limit=1] dw.rc.down_the_yard
scoreboard players reset @a[tag=dw_pt_rb_down_the_yard,limit=1] dw.rn.down_the_yard
tag @a[tag=dw_pt_rb_down_the_yard,limit=1] remove dw_rcg_down_the_yard
tp @a[tag=dw_pt_rb_down_the_yard,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rb_down_the_yard,limit=1] remove dw_pt_rb_down_the_yard
scoreboard players reset @a[name=dwrcb4,limit=1] dw.rc.down_the_yard
scoreboard players reset @a[name=dwrcb4,limit=1] dw.rn.down_the_yard
dummy dwrcb4 leave
