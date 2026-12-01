#> The Gallery: pulse `pulse/the-drip` beats and re-arms itself from world load (spec-0102)
# @dummy
# @timeout 100

scoreboard players reset @s
schedule clear gallery:pulse_the_drip
scoreboard players set #pclr_the_drip dw.sys 0
function gallery:pulse_the_drip
execute store result score #pclr_the_drip dw.sys run schedule clear gallery:pulse_the_drip
assert score #pclr_the_drip dw.sys matches 1
scoreboard players reset #pclr_the_drip dw.sys
