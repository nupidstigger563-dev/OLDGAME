"""Screenshot the primary screen (or a region) for testing the native game window."""
import sys, time
from PIL import ImageGrab
out = sys.argv[1] if len(sys.argv) > 1 else r"C:\Users\Admin\AppData\Local\Temp\opencode\shot.png"
try:
    im = ImageGrab.grab(all_screens=False)
except Exception as e:
    print("grab failed", e)
    sys.exit(1)
im.save(out)
print(out, im.size)
