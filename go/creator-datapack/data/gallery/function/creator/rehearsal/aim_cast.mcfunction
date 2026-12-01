kill @e[tag=dw_rh_probe]
scoreboard players set #ray dw.rh 0
execute anchored eyes positioned ^ ^ ^ run function gallery:creator/rehearsal/ray
execute if entity @e[tag=dw_rh_probe] run function gallery:creator/rehearsal/aim_at
execute unless entity @e[tag=dw_rh_probe] run say [DelveShotAim] no block within range — aim unchanged
kill @e[tag=dw_rh_probe]
