advancement revoke @s only gallery:copyist_interact
function gallery:cast_copyist
execute if score @s dw.cast matches 0 run dialog show @s gallery:copyist_copyist_root
execute if score @s dw.cast matches 1 run function gallery:bark_copyist_1
execute if score @s dw.cast matches 2 run function gallery:bark_copyist_2
