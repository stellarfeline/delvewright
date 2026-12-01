scoreboard players set #pst_sc_side_door dw.sys 0
execute unless score #sc_side_door dw.sys matches 1 run scoreboard players set #pst_sc_side_door dw.sys 1
execute if score #sc_side_door dw.sys matches 1 run scoreboard players set #pst_sc_side_door dw.sys 2
