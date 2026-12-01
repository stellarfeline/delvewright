$data modify storage dw:cs ret.x set from storage dw:cs places.p$(id).pos[0]
$data modify storage dw:cs ret.y set from storage dw:cs places.p$(id).pos[1]
$data modify storage dw:cs ret.z set from storage dw:cs places.p$(id).pos[2]
$data modify storage dw:cs ret.yaw set from storage dw:cs places.p$(id).rot[0]
$data modify storage dw:cs ret.pitch set from storage dw:cs places.p$(id).rot[1]
function gallery:cs_return_tp with storage dw:cs ret
