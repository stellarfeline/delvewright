scoreboard players add #kf_w_muster dw.sys 1
scoreboard players add @s dw.s_tokens 1
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
