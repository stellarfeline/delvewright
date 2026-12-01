item replace entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] weapon.mainhand with minecraft:poppy
execute as @e[tag=dw_npc_copyist,tag=dw_npc,limit=1] at @s anchored eyes run rotate @s facing 15.5 70.5 9.5
function gallery:cad_near_hall_oc_hear_the_curator_0
function gallery:cad_near_hall_oc_hear_the_curator_1
execute at @e[tag=dw_npc_curator,tag=dw_npc,limit=1] run playsound minecraft:entity.villager.celebrate neutral @a ~ ~ ~
