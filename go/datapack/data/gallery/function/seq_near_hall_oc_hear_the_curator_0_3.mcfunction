item replace entity @e[tag=dw_npc_curator,tag=dw_npc,limit=1] weapon.mainhand with minecraft:air
tag @e[tag=dw_pup_standard_bearer] add dw_watch
execute as @e[tag=dw_npc_copyist,tag=dw_npc,limit=1] run rotate @s 180 0
execute as @e[tag=dw_actor_hall_moth,limit=1] run attribute @s minecraft:scale base set 1
