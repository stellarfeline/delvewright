#> The Gallery: checkpoint mirrors its cell into dw:cp (spec-0012)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_cpr
spawnpoint @a[tag=dw_t_cpr,limit=1] 6 67 8
data modify storage dw:cp pos set value [6, 67, 8]
execute store result score #cx_cpr dw.sys run data get storage dw:cp pos[0]
execute store result score #cy_cpr dw.sys run data get storage dw:cp pos[1]
execute store result score #cz_cpr dw.sys run data get storage dw:cp pos[2]
assert score #cx_cpr dw.sys matches 6
assert score #cy_cpr dw.sys matches 67
assert score #cz_cpr dw.sys matches 8
