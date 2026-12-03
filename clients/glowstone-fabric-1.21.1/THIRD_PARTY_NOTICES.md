# Third-party notices

## SelfNametag (adapted nameplate visibility logic)

The local-player nameplate visibility hook in Glowstone Client is adapted from the
Minecraft 1.21.1 branch of [Fix85/SelfNametag](https://github.com/Fix85/SelfNametag),
Copyright (c) 2026 Fix85. The implementation uses Minecraft's normal nameplate
renderer and enables it for the local player in third person.

The upstream component is licensed under the MIT License:

MIT License

Copyright (c) 2026 Fix85

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.


## AppleSkin (runtime dependency)

Glowstone profiles install the official AppleSkin Fabric mod from Modrinth at first launch.
Glowstone's optional `AppleSkinSaturationColorMixin` only changes the tint used by
AppleSkin's native saturation overlay; food values, preview rendering and hunger logic
remain implemented by AppleSkin. AppleSkin is licensed under the Unlicense:
https://github.com/squeek502/AppleSkin
