#!/usr/bin/env python3
"""
Create Windows .ico file from multiple PNG sources.
Run this locally or in CI to generate icon.ico
"""
import struct
from pathlib import Path

try:
    from PIL import Image
except ImportError:
    print("Installing Pillow...")
    import subprocess
    subprocess.check_call(["pip", "install", "Pillow"])
    from PIL import Image

def create_ico(png_paths, ico_path, sizes=None):
    """
    Create an ICO file from multiple PNG files.
    
    ICO format:
    - 6 byte header
    - 16 byte directory entry per image
    - Image data (PNG format stored directly)
    """
    if sizes is None:
        sizes = [(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    
    images = []
    for png_path in png_paths:
        img = Image.open(png_path).convert("RGBA")
        images.append(img)
    
    # Create all required sizes from the largest source
    largest = max(images, key=lambda x: x.width * x.height)
    all_images = []
    
    for size in sizes:
        # Find best source image
        best = min(images, key=lambda x: abs(x.width - size[0]) + abs(x.height - size[1]))
        resized = best.resize(size, Image.Resampling.LANCZOS)
        all_images.append(resized)
    
    # Write ICO
    with open(ico_path, "wb") as f:
        # ICO header: 0 (reserved), 1 (type), count
        f.write(struct.pack("<HHH", 0, 1, len(all_images)))
        
        # Directory entries (16 bytes each)
        offset = 6 + 16 * len(all_images)
        image_data = []
        
        for img in all_images:
            # Save as PNG to bytes
            from io import BytesIO
            buf = BytesIO()
            img.save(buf, format="PNG")
            png_bytes = buf.getvalue()
            
            w = img.width if img.width < 256 else 0
            h = img.height if img.height < 256 else 0
            
            # Directory entry
            f.write(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(png_bytes), offset))
            
            image_data.append(png_bytes)
            offset += len(png_bytes)
        
        # Write image data
        for data in image_data:
            f.write(data)
    
    print(f"Created {ico_path} with {len(all_images)} images")

if __name__ == "__main__":
    base = Path(__file__).parent
    pngs = [
        base / "icon16.png",
        base / "icon32.png",
        base / "icon64.png",
    ]
    
    # Verify all exist
    for p in pngs:
        if not p.exists():
            print(f"Missing: {p}")
            exit(1)
    
    create_ico(pngs, base / "icon.ico")
    print("Done!")