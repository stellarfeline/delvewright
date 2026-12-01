#> The Gallery: race `race/down-the-basin` is over when the member who started it finishes, though another present member never started (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rb_down_the_basin
dummy dwrcb3 spawn
tp @a[name=dwrcb3,limit=1] 519 70 144
function gallery:race_down_the_basin_start
tp @a[tag=dw_pt_rb_down_the_basin,limit=1] 519 65 144
execute as @a[name=dwrcb3,limit=1] run function gallery:race_down_the_basin_body
execute as @a[tag=dw_pt_rb_down_the_basin,limit=1] run function gallery:race_down_the_basin_body
assert score @a[tag=dw_pt_rb_down_the_basin,limit=1] dw.rc.down_the_basin matches 1
assert score @a[name=dwrcb3,limit=1] dw.rc.down_the_basin matches 0
assert score #ron_down_the_basin dw.sys matches 0
assert score #rfin_down_the_basin dw.sys matches 1
function gallery:race_down_the_basin_end
scoreboard players set #rfin_down_the_basin dw.sys 0
scoreboard players set #r1st_down_the_basin dw.sys 0
scoreboard players reset @a[tag=dw_pt_rb_down_the_basin,limit=1] dw.rc.down_the_basin
scoreboard players reset @a[tag=dw_pt_rb_down_the_basin,limit=1] dw.rn.down_the_basin
tag @a[tag=dw_pt_rb_down_the_basin,limit=1] remove dw_rcg_down_the_basin
tp @a[tag=dw_pt_rb_down_the_basin,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rb_down_the_basin,limit=1] remove dw_pt_rb_down_the_basin
scoreboard players reset @a[name=dwrcb3,limit=1] dw.rc.down_the_basin
scoreboard players reset @a[name=dwrcb3,limit=1] dw.rn.down_the_basin
dummy dwrcb3 leave
