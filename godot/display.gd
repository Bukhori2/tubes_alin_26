extends Sprite2D

var host: JavaScriptObject
var last_frame := -1
var surface: ImageTexture

func _ready() -> void:
    host = JavaScriptBridge.get_interface("valleyDisplay")

func _process(_delta: float) -> void:
    if host == null or int(host.frame) == last_frame:
        return
    var pixels: PackedByteArray = JavaScriptBridge.eval("window.valleyDisplay.pixels", true)
    if pixels.size() != 320 * 180 * 4:
        return
    var image := Image.create_from_data(320, 180, false, Image.FORMAT_RGBA8, pixels)
    if surface == null:
        surface = ImageTexture.create_from_image(image)
        texture = surface
        host.show()
    else:
        surface.update(image)
    last_frame = int(host.frame)
