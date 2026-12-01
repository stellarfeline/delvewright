execute store result score #acen_x dw.sys run data get entity @s Pos[0] 100
execute store result score #acen_y dw.sys run data get entity @s Pos[1] 100
execute store result score #acen_z dw.sys run data get entity @s Pos[2] 100
tellraw @a {"color":"dark_gray","extra":[{"score":{"name":"#acen_seq","objective":"dw.sys"}},{"text":" 1 "},{"score":{"name":"#acen_x","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#acen_y","objective":"dw.sys"}},{"text":" "},{"score":{"name":"#acen_z","objective":"dw.sys"}},{"text":"]"}],"text":"[dw:actor gallery actor/the-sleeper "}
