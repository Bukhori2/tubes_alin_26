export function connectGodot(fallback) {
    const screen = document.createElement('canvas');
    screen.width = 320;
    screen.height = 180;
    screen.id = 'godot-screen';
    screen.setAttribute('aria-hidden','true');
    fallback.after(screen);
    const host = {
        pixels: new Uint8Array(320 * 180 * 4),
        frame: -1,
        show() { screen.classList.add('ready'); }
    };
    window.valleyDisplay = host;
    const script = document.createElement('script');
    script.src = '/godot/valley.js';
    const status = document.getElementById('renderer-link');
    const failed = () => {
        screen.classList.remove('ready');
        status.textContent = 'Godot belum tersedia · gunakan tampilan standar';
    };
    screen.addEventListener('webglcontextlost', failed);
    script.onerror = failed;
    script.onload = async () => {
        try {
            const renderer = new window.Engine({
                executable: '/godot/valley', canvas: screen, canvasResizePolicy: 0,
                focusCanvas: false, onExit: failed
            });
            await renderer.startGame();
        } catch (error) { console.warn('Godot Web',error); failed(); }
    };
    document.head.append(script);
    return host;
}
