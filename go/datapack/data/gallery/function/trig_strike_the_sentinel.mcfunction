scoreboard players set #trig_strike_the_sentinel dw.sys 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery trigger/strike-the-sentinel]"}
scoreboard players add #party dw.s_sentinel_hits 1
execute if score #party dw.s_sentinel_hits matches 3.. run function gallery:asm_cue_sentinel_2
execute if score #party dw.s_sentinel_hits matches 3.. run scoreboard players set #party dw.f_sentinel_sunk 1
