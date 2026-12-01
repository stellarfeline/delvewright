scoreboard players add #wcen_n dw.sys 1
execute if entity @s[tag=dw_brand_loft_bat] run scoreboard players add #wcen_b dw.sys 1
execute store result score #wcen_h dw.sys run data get entity @s Health 100
execute store result score #wcen_m dw.sys run attribute @s minecraft:max_health get 100
execute if score #wcen_h dw.sys < #wcen_m dw.sys run scoreboard players add #wcen_d dw.sys 1
execute store result score #wcen_x dw.sys run data get entity @s Pos[0] 100
execute store result score #wcen_y dw.sys run data get entity @s Pos[1] 100
execute store result score #wcen_z dw.sys run data get entity @s Pos[2] 100
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#wcen_seq","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_x","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_y","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_z","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_h","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#wcen_m","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:censusmob gallery wave/loft-bat "}
