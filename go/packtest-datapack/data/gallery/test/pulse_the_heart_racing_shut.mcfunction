#> The Gallery: pulse `pulse/the-heart-racing` stops within one interval of its gate shutting (spec-0102)
# @dummy
# @timeout 100

scoreboard players reset @s
scoreboard players set #party dw.f_boarded 1
scoreboard players reset #party dw.f_boarded
scoreboard players set #pulse_the_heart_racing dw.sys 1
schedule clear gallery:pulse_the_heart_racing
scoreboard players set #pclr_the_heart_racing dw.sys 0
function gallery:pulse_the_heart_racing
assert score #pulse_the_heart_racing dw.sys matches 0
execute store result score #pclr_the_heart_racing dw.sys run schedule clear gallery:pulse_the_heart_racing
assert score #pclr_the_heart_racing dw.sys matches 0
scoreboard players set #pulse_the_heart_racing dw.sys 0
scoreboard players reset #pclr_the_heart_racing dw.sys
scoreboard players reset #party dw.f_boarded
