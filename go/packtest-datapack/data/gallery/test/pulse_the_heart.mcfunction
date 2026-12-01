#> The Gallery: pulse `pulse/the-heart` begins beating on the tick its gate opens (spec-0102)
# @dummy
# @timeout 100

scoreboard players reset @s
scoreboard players set #party dw.f_lid_fell 1
scoreboard players set #party dw.f_lid_fell 1
scoreboard players reset #party dw.f_boarded
scoreboard players set #pulse_the_heart dw.sys 0
schedule clear gallery:pulse_the_heart
scoreboard players set #pclr_the_heart dw.sys 0
execute if score #party dw.f_lid_fell matches 1 unless score #party dw.f_boarded matches 1 if score #party dw.f_lid_fell matches 1 unless score #pulse_the_heart dw.sys matches 1 run function gallery:pulse_the_heart
assert score #pulse_the_heart dw.sys matches 1
execute store result score #pclr_the_heart dw.sys run schedule clear gallery:pulse_the_heart
assert score #pclr_the_heart dw.sys matches 1
scoreboard players set #pulse_the_heart dw.sys 0
scoreboard players reset #pclr_the_heart dw.sys
scoreboard players reset #party dw.f_lid_fell
scoreboard players reset #party dw.f_lid_fell
scoreboard players reset #party dw.f_boarded
