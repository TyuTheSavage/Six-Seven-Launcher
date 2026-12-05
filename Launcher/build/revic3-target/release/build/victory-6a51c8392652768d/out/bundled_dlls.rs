struct BundledFile {
    name: &'static str,
    raw_len: usize,
    hash: [u8; 32],
    compressed: &'static [u8],
}

const FIDELITYFX: [BundledFile; 4] = [
    BundledFile {
        name: "LICENSE.txt",
        raw_len: 1088,
        hash: [30, 54, 41, 186, 33, 27, 251, 215, 242, 225, 245, 54, 40, 243, 210, 90, 77, 212, 69, 201, 103, 108, 162, 96, 36, 251, 66, 58, 15, 249, 210, 189],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/ffx_LICENSE.txt.zlib")),
    },
    BundledFile {
        name: "amd_fidelityfx_loader_dx12.dll",
        raw_len: 39184,
        hash: [202, 173, 34, 24, 123, 166, 8, 40, 78, 201, 18, 19, 82, 2, 174, 21, 80, 107, 233, 68, 173, 46, 60, 22, 137, 173, 148, 70, 49, 196, 23, 199],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/ffx_amd_fidelityfx_loader_dx12.dll.zlib")),
    },
    BundledFile {
        name: "amd_fidelityfx_upscaler_dx12.dll",
        raw_len: 57664272,
        hash: [228, 230, 199, 184, 103, 184, 248, 118, 126, 191, 113, 15, 217, 113, 135, 210, 20, 50, 84, 36, 88, 202, 85, 232, 22, 183, 178, 128, 63, 233, 120, 52],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/ffx_amd_fidelityfx_upscaler_dx12.dll.zlib")),
    },
    BundledFile {
        name: "amd_fidelityfx_framegeneration_dx12.dll",
        raw_len: 29679376,
        hash: [179, 150, 178, 166, 101, 94, 129, 5, 22, 186, 155, 178, 241, 142, 222, 147, 28, 188, 209, 39, 27, 120, 158, 146, 217, 136, 124, 254, 117, 156, 74, 233],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/ffx_amd_fidelityfx_framegeneration_dx12.dll.zlib")),
    },
];

const STREAMLINE: [BundledFile; 8] = [
    BundledFile {
        name: "sl.interposer.dll",
        raw_len: 652928,
        hash: [242, 136, 28, 17, 196, 49, 198, 47, 223, 50, 170, 55, 38, 151, 189, 72, 251, 41, 115, 173, 165, 97, 83, 170, 136, 157, 112, 89, 255, 164, 41, 18],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.interposer.dll.zlib")),
    },
    BundledFile {
        name: "sl.common.dll",
        raw_len: 843392,
        hash: [68, 200, 151, 151, 220, 9, 123, 47, 248, 192, 87, 194, 152, 8, 109, 203, 115, 211, 180, 209, 147, 18, 21, 177, 189, 92, 184, 102, 64, 17, 239, 38],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.common.dll.zlib")),
    },
    BundledFile {
        name: "sl.dlss.dll",
        raw_len: 422016,
        hash: [59, 156, 84, 93, 144, 213, 50, 8, 4, 73, 106, 184, 167, 210, 148, 64, 231, 138, 46, 86, 237, 158, 71, 0, 54, 71, 16, 19, 56, 51, 45, 153],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.dlss.dll.zlib")),
    },
    BundledFile {
        name: "sl.dlss_g.dll",
        raw_len: 636032,
        hash: [221, 176, 216, 232, 80, 68, 244, 160, 0, 73, 112, 98, 45, 8, 40, 103, 80, 165, 63, 19, 8, 65, 212, 197, 62, 82, 105, 206, 226, 81, 38, 112],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.dlss_g.dll.zlib")),
    },
    BundledFile {
        name: "sl.pcl.dll",
        raw_len: 360064,
        hash: [249, 93, 119, 116, 139, 29, 140, 29, 196, 7, 44, 43, 125, 135, 92, 251, 74, 155, 212, 110, 33, 129, 79, 97, 118, 245, 92, 217, 167, 222, 140, 224],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.pcl.dll.zlib")),
    },
    BundledFile {
        name: "sl.reflex.dll",
        raw_len: 388736,
        hash: [215, 160, 179, 163, 5, 0, 37, 121, 209, 174, 41, 223, 109, 218, 223, 219, 117, 184, 85, 241, 219, 155, 125, 39, 57, 37, 133, 39, 246, 148, 82, 166],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_sl.reflex.dll.zlib")),
    },
    BundledFile {
        name: "nvngx_dlss.dll",
        raw_len: 58956912,
        hash: [59, 165, 117, 233, 78, 25, 130, 178, 3, 123, 231, 131, 128, 46, 102, 145, 51, 40, 37, 75, 99, 43, 90, 184, 205, 216, 161, 233, 15, 213, 75, 171],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_nvngx_dlss.dll.zlib")),
    },
    BundledFile {
        name: "nvngx_dlssg.dll",
        raw_len: 7460976,
        hash: [45, 37, 167, 228, 58, 166, 160, 80, 28, 0, 177, 46, 38, 84, 84, 47, 219, 67, 90, 80, 166, 79, 77, 208, 198, 90, 53, 168, 204, 165, 118, 110],
        compressed: include_bytes!(concat!(env!("OUT_DIR"), "/sl_nvngx_dlssg.dll.zlib")),
    },
];
