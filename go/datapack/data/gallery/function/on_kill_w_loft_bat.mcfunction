scoreboard players add #kf_w_loft_bat dw.sys 1
scoreboard players set #jr_climb_the_loft.3 dw.guide 1
scoreboard players add #epoch dw.guide 1
execute unless score #party dw.os_climb_the_loft matches 1 run function gallery:settle_failed_o_climb_the_loft
tellraw @s {"fallback":"The bat falls, and up on the mezzanine the lamps it kept go out.","translate":"delve.gallery.wave.loft-bat.on_kill.2.narrate"}
