scoreboard players add #acen_seq dw.sys 1
execute unless entity @e[type=minecraft:warden,tag=dw_actor_the_sleeper,tag=!dw_pup_the_sleeper,limit=1] run tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#acen_seq","objective":"dw.sys"}},{"text":" 0"},{"text":"]"}],"text":"[dw:actor gallery actor/the-sleeper "}
execute as @e[type=minecraft:warden,tag=dw_actor_the_sleeper,tag=!dw_pup_the_sleeper,limit=1] run function gallery:actor_census_one_the_sleeper
