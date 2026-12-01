#> The Gallery: resting at a bonfire moves the party checkpoint (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
data modify storage dw:cp pos set value [0, 0, 0]
function gallery:bonfire_rest_0
execute store result score #bc0_bfr dw.sys run data get storage dw:cp pos[0]
assert score #bc0_bfr dw.sys matches 6
execute store result score #bc1_bfr dw.sys run data get storage dw:cp pos[1]
assert score #bc1_bfr dw.sys matches 67
execute store result score #bc2_bfr dw.sys run data get storage dw:cp pos[2]
assert score #bc2_bfr dw.sys matches 8
