#> The Gallery: race `race/along-the-line` is over when the member who started it finishes, though another present member never started (spec-0139)
# @dummy
# @timeout 100

scoreboard players reset @s
tag @p add dw_pt_rb_along_the_line
dummy dwrcb5 spawn
tp @a[name=dwrcb5,limit=1] 516 70 161
function gallery:race_along_the_line_start
tp @a[tag=dw_pt_rb_along_the_line,limit=1] 516 65 161
execute as @a[name=dwrcb5,limit=1] run function gallery:race_along_the_line_body
execute as @a[tag=dw_pt_rb_along_the_line,limit=1] run function gallery:race_along_the_line_body
assert score @a[tag=dw_pt_rb_along_the_line,limit=1] dw.rc.along_the_line matches 1
assert score @a[name=dwrcb5,limit=1] dw.rc.along_the_line matches 0
assert score #ron_along_the_line dw.sys matches 0
assert score #rfin_along_the_line dw.sys matches 1
function gallery:race_along_the_line_end
scoreboard players set #rfin_along_the_line dw.sys 0
scoreboard players set #r1st_along_the_line dw.sys 0
scoreboard players reset @a[tag=dw_pt_rb_along_the_line,limit=1] dw.rc.along_the_line
scoreboard players reset @a[tag=dw_pt_rb_along_the_line,limit=1] dw.rn.along_the_line
tag @a[tag=dw_pt_rb_along_the_line,limit=1] remove dw_rcg_along_the_line
tp @a[tag=dw_pt_rb_along_the_line,limit=1] ~ ~ ~
tag @a[tag=dw_pt_rb_along_the_line,limit=1] remove dw_pt_rb_along_the_line
scoreboard players reset @a[name=dwrcb5,limit=1] dw.rc.along_the_line
scoreboard players reset @a[name=dwrcb5,limit=1] dw.rn.along_the_line
dummy dwrcb5 leave
