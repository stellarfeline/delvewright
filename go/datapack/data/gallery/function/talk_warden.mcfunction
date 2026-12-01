advancement revoke @s only gallery:warden_interact
function gallery:cast_warden
execute if score @s dw.cast matches 0 run dialog show @s gallery:warden_warden_root
