scoreboard players set #stk_amt dw.sys 0
scoreboard players set #stk_got dw.sys 0
execute as @a run function gallery:stk_pool_keepsake
execute if score #stk_got dw.sys matches 1.. run scoreboard players operation @s dw.s_keepsake += #stk_amt dw.sys
execute if score #stk_got dw.sys matches 1.. run title @s actionbar {"fallback":"You take back the keepsake.","translate":"delve.gallery.stake.keepsake.collected"}
