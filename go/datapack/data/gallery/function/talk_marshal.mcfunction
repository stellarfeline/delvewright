advancement revoke @s only gallery:marshal_interact
function gallery:cast_marshal
execute if score @s dw.cast matches 0 run dialog show @s gallery:marshal_marshal_root
execute if score @s dw.cast matches 1 run function gallery:bark_marshal_1
execute if score @s dw.cast matches 2 run dialog show @s gallery:marshal_marshal_root
execute if score @s dw.cast matches 3 run function gallery:show_marshal_marshal_read
execute if score @s dw.cast matches 4 run function gallery:show_marshal_marshal_skipped
