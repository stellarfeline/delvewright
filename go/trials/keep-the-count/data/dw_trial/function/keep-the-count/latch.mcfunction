execute if score #latch dw.trial matches 0 as @a[tag=dw_trial_body,limit=1] if score #party dw.c_count_kept matches 1 run scoreboard players set #latch dw.trial 1
scoreboard players add #ticks dw.trial 1
execute if score #latch dw.trial matches 0 if score #ticks dw.trial matches 41.. run scoreboard players set #latch dw.trial 2
