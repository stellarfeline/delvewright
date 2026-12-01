scoreboard players set #trig_strike_the_hearth dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/strike-the-hearth]"}
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run playsound minecraft:block.campfire.crackle ambient @s 5 67 9
scoreboard players add #party dw.s_hearth_struck 1
