#> The Gallery: damage subtracts 2 half-hearts (minecraft:magic) (spec-0014)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_dmgtest]
execute at @p run summon minecraft:zombie ~ ~ ~ {Tags:["dw_dmgtest"],NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:20f}
execute store result score #hp0_dmg dw.sys run data get entity @e[tag=dw_dmgtest,limit=1] Health 100
damage @e[tag=dw_dmgtest,limit=1] 2 minecraft:magic
execute store result score #hp1_dmg dw.sys run data get entity @e[tag=dw_dmgtest,limit=1] Health 100
scoreboard players operation #drop_dmg dw.sys = #hp0_dmg dw.sys
scoreboard players operation #drop_dmg dw.sys -= #hp1_dmg dw.sys
assert score #drop_dmg dw.sys matches 1..
kill @e[tag=dw_dmgtest]
