data modify storage dw:region cp.x set from storage dw:cp pos[0]
data modify storage dw:region cp.y set from storage dw:cp pos[1]
data modify storage dw:region cp.z set from storage dw:cp pos[2]
execute as @a[tag=!dw_cutscene,tag=!dw_free] unless entity @s[x=-16,dx=555,y=56,dy=968,z=-16,dz=239] run function gallery:boundary_return with storage dw:region cp
schedule function gallery:boundary_tick 20t
