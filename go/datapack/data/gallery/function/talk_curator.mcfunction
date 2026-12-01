advancement revoke @s only gallery:curator_interact
function gallery:cast_curator
execute if score @s dw.cast matches 0 run function gallery:show_curator_curator_root
execute if score @s dw.cast matches 1 run function gallery:show_curator_curator_root
