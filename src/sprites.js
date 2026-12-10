// Pembantu sprite pixel 2D untuk dunia 3D V-Resonance.
import * as THREE from 'three';

// Tekstur dimuat dengan filter Nearest agar tetap tajam seperti pixel-art.
export async function loadPixelTexture(loader, url) {
  const texture = await loader.loadAsync(url);
  texture.magFilter = THREE.NearestFilter;
  texture.minFilter = THREE.NearestFilter;
  texture.generateMipmaps = false;
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

// Billboard: sprite 2D yang selalu menghadap kamera, ditempatkan di dunia 3D.
export function makeBillboard(texture, { width = 2.4, height = 2.4, y = null } = {}) {
  const material = new THREE.SpriteMaterial({
    map: texture,
    transparent: true,
    alphaTest: 0.1,
  });
  const sprite = new THREE.Sprite(material);
  sprite.scale.set(width, height, 1);
  sprite.position.y = y === null ? height / 2 : y;
  return sprite;
}
