advancement revoke @s only gallery:sc_side_door
execute unless score #sc_side_door dw.sys matches 1 run tag @s add dw_acted_sc_side_door
execute unless score #sc_side_door dw.sys matches 1 run function gallery:shortcut_open_side_door
