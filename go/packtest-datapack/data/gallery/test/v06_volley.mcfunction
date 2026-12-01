#> The Gallery: a volley saturates every standable cell of its kill zone (spec-0022)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_volley
execute store result score #vbase_0 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.601929d,0.300965d,2.407717d]}]
execute store result score #vbase_1 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.310087d,2.480695d]}]
execute store result score #vbase_2 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.601929d,0.300965d,2.407717d]}]
execute store result score #vbase_3 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.487950d,0.243975d,2.439750d]}]
execute store result score #vbase_4 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.248759d,2.487593d]}]
execute store result score #vbase_5 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.487950d,0.243975d,2.439750d]}]
execute store result score #vbase_6 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.399043d,0.598565d,2.394261d]}]
execute store result score #vbase_7 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.606339d,2.425356d]}]
execute store result score #vbase_8 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.399043d,0.598565d,2.394261d]}]
tp @a[tag=dw_pt_volley] 14.5 67 23.5
function gallery:volley_65bdb04604dd0f7f_s0
execute store result score #vpost_0 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.601929d,0.300965d,2.407717d]}]
execute store result score #vgain_0 dw.sys run scoreboard players get #vpost_0 dw.sys
scoreboard players operation #vgain_0 dw.sys -= #vbase_0 dw.sys
assert score #vgain_0 dw.sys matches 2..
execute store result score #vpost_1 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.310087d,2.480695d]}]
execute store result score #vgain_1 dw.sys run scoreboard players get #vpost_1 dw.sys
scoreboard players operation #vgain_1 dw.sys -= #vbase_1 dw.sys
assert score #vgain_1 dw.sys matches 1..
execute store result score #vpost_2 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.601929d,0.300965d,2.407717d]}]
execute store result score #vgain_2 dw.sys run scoreboard players get #vpost_2 dw.sys
scoreboard players operation #vgain_2 dw.sys -= #vbase_2 dw.sys
assert score #vgain_2 dw.sys matches 1..
execute store result score #vpost_3 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.487950d,0.243975d,2.439750d]}]
execute store result score #vgain_3 dw.sys run scoreboard players get #vpost_3 dw.sys
scoreboard players operation #vgain_3 dw.sys -= #vbase_3 dw.sys
assert score #vgain_3 dw.sys matches 1..
execute store result score #vpost_4 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.248759d,2.487593d]}]
execute store result score #vgain_4 dw.sys run scoreboard players get #vpost_4 dw.sys
scoreboard players operation #vgain_4 dw.sys -= #vbase_4 dw.sys
assert score #vgain_4 dw.sys matches 1..
execute store result score #vpost_5 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.487950d,0.243975d,2.439750d]}]
execute store result score #vgain_5 dw.sys run scoreboard players get #vpost_5 dw.sys
scoreboard players operation #vgain_5 dw.sys -= #vbase_5 dw.sys
assert score #vgain_5 dw.sys matches 1..
execute store result score #vpost_6 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.399043d,0.598565d,2.394261d]}]
execute store result score #vgain_6 dw.sys run scoreboard players get #vpost_6 dw.sys
scoreboard players operation #vgain_6 dw.sys -= #vbase_6 dw.sys
assert score #vgain_6 dw.sys matches 1..
execute store result score #vpost_7 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.606339d,2.425356d]}]
execute store result score #vgain_7 dw.sys run scoreboard players get #vpost_7 dw.sys
scoreboard players operation #vgain_7 dw.sys -= #vbase_7 dw.sys
assert score #vgain_7 dw.sys matches 1..
execute store result score #vpost_8 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.399043d,0.598565d,2.394261d]}]
execute store result score #vgain_8 dw.sys run scoreboard players get #vpost_8 dw.sys
scoreboard players operation #vgain_8 dw.sys -= #vbase_8 dw.sys
assert score #vgain_8 dw.sys matches 1..
tp @a[tag=dw_pt_volley] 15.5 67 23.5
execute store result score #vmid_0 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.601929d,0.300965d,2.407717d]}]
execute store result score #vmid_1 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.310087d,2.480695d]}]
execute store result score #vmid_2 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.601929d,0.300965d,2.407717d]}]
execute store result score #vmid_3 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.487950d,0.243975d,2.439750d]}]
execute store result score #vmid_4 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.248759d,2.487593d]}]
execute store result score #vmid_5 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.487950d,0.243975d,2.439750d]}]
execute store result score #vmid_6 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.399043d,0.598565d,2.394261d]}]
execute store result score #vmid_7 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.606339d,2.425356d]}]
execute store result score #vmid_8 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.399043d,0.598565d,2.394261d]}]
function gallery:volley_65bdb04604dd0f7f_s1
execute store result score #vend_0 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.601929d,0.300965d,2.407717d]}]
execute store result score #vg2_0 dw.sys run scoreboard players get #vend_0 dw.sys
scoreboard players operation #vg2_0 dw.sys -= #vmid_0 dw.sys
assert score #vg2_0 dw.sys matches 1..
execute store result score #vend_1 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.310087d,2.480695d]}]
execute store result score #vg2_1 dw.sys run scoreboard players get #vend_1 dw.sys
scoreboard players operation #vg2_1 dw.sys -= #vmid_1 dw.sys
assert score #vg2_1 dw.sys matches 2..
execute store result score #vend_2 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.601929d,0.300965d,2.407717d]}]
execute store result score #vg2_2 dw.sys run scoreboard players get #vend_2 dw.sys
scoreboard players operation #vg2_2 dw.sys -= #vmid_2 dw.sys
assert score #vg2_2 dw.sys matches 1..
execute store result score #vend_3 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.487950d,0.243975d,2.439750d]}]
execute store result score #vg2_3 dw.sys run scoreboard players get #vend_3 dw.sys
scoreboard players operation #vg2_3 dw.sys -= #vmid_3 dw.sys
assert score #vg2_3 dw.sys matches 1..
execute store result score #vend_4 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.248759d,2.487593d]}]
execute store result score #vg2_4 dw.sys run scoreboard players get #vend_4 dw.sys
scoreboard players operation #vg2_4 dw.sys -= #vmid_4 dw.sys
assert score #vg2_4 dw.sys matches 1..
execute store result score #vend_5 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.487950d,0.243975d,2.439750d]}]
execute store result score #vg2_5 dw.sys run scoreboard players get #vend_5 dw.sys
scoreboard players operation #vg2_5 dw.sys -= #vmid_5 dw.sys
assert score #vg2_5 dw.sys matches 1..
execute store result score #vend_6 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[-0.399043d,0.598565d,2.394261d]}]
execute store result score #vg2_6 dw.sys run scoreboard players get #vend_6 dw.sys
scoreboard players operation #vg2_6 dw.sys -= #vmid_6 dw.sys
assert score #vg2_6 dw.sys matches 1..
execute store result score #vend_7 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.000000d,0.606339d,2.425356d]}]
execute store result score #vg2_7 dw.sys run scoreboard players get #vend_7 dw.sys
scoreboard players operation #vg2_7 dw.sys -= #vmid_7 dw.sys
assert score #vg2_7 dw.sys matches 1..
execute store result score #vend_8 dw.sys if entity @e[type=minecraft:arrow,nbt={Motion:[0.399043d,0.598565d,2.394261d]}]
execute store result score #vg2_8 dw.sys run scoreboard players get #vend_8 dw.sys
scoreboard players operation #vg2_8 dw.sys -= #vmid_8 dw.sys
assert score #vg2_8 dw.sys matches 1..
