advancement revoke @s only gallery:groom_interact
function gallery:cast_groom
execute if score @s dw.cast matches 0 run function gallery:show_groom_groom_root
execute if score @s dw.cast matches 1 run function gallery:show_groom_groom_root
