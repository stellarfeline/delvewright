$data modify storage dw:rehearsal shots[$(s)].path append value {x:$(x),y:$(y),z:$(z)}
$data modify storage dw:rehearsal arg.old set from storage dw:rehearsal shots[$(s)].pstr
function gallery:creator/rehearsal/mark_join with storage dw:rehearsal arg
