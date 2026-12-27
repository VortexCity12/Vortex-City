//! libdeflate's whole-buffer zlib decompression (libdeflate 1.27, Eric Biggers, MIT), built from its source folder
//! by `build.rs`, behind a small safe type: one decompressor per thread.

use std::ffi::c_void;
use std::mem::MaybeUninit;

unsafe extern "C" {
    fn libdeflate_alloc_decompressor() -> *mut c_void;
    fn libdeflate_free_decompressor(d: *mut c_void);
    fn libdeflate_zlib_decompress_ex(
        d: *mut c_void,
        input: *const c_void,
        in_nbytes: usize,
        out: *mut c_void,
        out_nbytes_avail: usize,
        actual_in_nbytes_ret: *mut usize,
        actual_out_nbytes_ret: *mut usize,
    ) -> i32;
    fn libdeflate_deflate_decompress_ex(
        d: *mut c_void,
        input: *const c_void,
        in_nbytes: usize,
        out: *mut c_void,
        out_nbytes_avail: usize,
        actual_in_nbytes_ret: *mut usize,
        actual_out_nbytes_ret: *mut usize,
    ) -> i32;
}

/// What a decompression ended with (`enum libdeflate_result`): 1 bad data, 2 short output (not given when the
/// actual size is asked for), 3 insufficient space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub i32);

/// A decompressor (a few KB of tables); not shared between threads.
pub struct Decompressor(*mut c_void);

impl Decompressor {
    pub fn new() -> Option<Decompressor> {
        // SAFETY: a plain call; null when out of memory.
        let d = unsafe { libdeflate_alloc_decompressor() };
        (!d.is_null()).then_some(Decompressor(d))
    }

    /// Decompresses the zlib stream at the start of `input` into `out`: the bytes written (the stream may be
    /// shorter than `out`; bytes after the stream in `input` are left alone). Its Adler-32 is checked.
    pub fn zlib(&mut self, input: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        // SAFETY: MaybeUninit<u8> has the same layout as u8. The decoder
        // only writes bytes, so initialized output stays initialized.
        let out = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().cast(), out.len()) };
        self.zlib_uninit(input, out)
    }

    /// Like [`Self::zlib`], but accepts uninitialized storage. Only an
    /// `Ok(n)` guarantees that the first `n` bytes are initialized and
    /// verified. A failed decode may have partially written the output.
    pub fn zlib_uninit(&mut self, input: &[u8], out: &mut [MaybeUninit<u8>]) -> Result<usize, Error> {
        let (mut used, mut written) = (0usize, 0usize);
        // SAFETY: a live decompressor, readable input and exclusive writable
        // output. libdeflate needs no initial contents in the output buffer.
        let r = unsafe {
            libdeflate_zlib_decompress_ex(
                self.0,
                input.as_ptr().cast(),
                input.len(),
                out.as_mut_ptr().cast(),
                out.len(),
                &mut used,
                &mut written,
            )
        };
        if r == 0 { Ok(written) } else { Err(Error(r)) }
    }

    /// Decompresses the raw DEFLATE stream at the start of `input` into `out`,
    /// returning the bytes written. Trailing bytes after the stream are ignored.
    pub fn deflate(&mut self, input: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        // SAFETY: MaybeUninit<u8> has the same layout as u8. The decoder
        // only writes bytes, so initialized output stays initialized.
        let out = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().cast(), out.len()) };
        self.deflate_uninit(input, out)
    }

    /// Like [`Self::deflate`], but accepts uninitialized storage. Only an
    /// `Ok(n)` guarantees that the first `n` bytes are initialized. A failed
    /// decode may have partially written the output.
    pub fn deflate_uninit(&mut self, input: &[u8], out: &mut [MaybeUninit<u8>]) -> Result<usize, Error> {
        let (mut used, mut written) = (0usize, 0usize);
        // SAFETY: a live decompressor, readable input and exclusive writable
        // output. libdeflate needs no initial contents in the output buffer.
        let r = unsafe {
            libdeflate_deflate_decompress_ex(
                self.0,
                input.as_ptr().cast(),
                input.len(),
                out.as_mut_ptr().cast(),
                out.len(),
                &mut used,
                &mut written,
            )
        };
        if r == 0 { Ok(written) } else { Err(Error(r)) }
    }
}

impl Drop for Decompressor {
    fn drop(&mut self) {
        // SAFETY: the decompressor this owns.
        unsafe { libdeflate_free_decompressor(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Python's `zlib.compress(b"hello hello hello hello")`, then three bytes that are not the stream's.
    const HELLO: [u8; 19] = [
        0x78, 0x9c, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x27, 0x01, 0x68, 0x03, 0x08,
        0xb1, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn zlib_uninit_matches_zlib_and_leaves_len_zero_on_error() {
        let mut d = Decompressor::new().unwrap();
        let mut bad = HELLO;
        bad[15] ^= 1;
        let len = b"hello hello hello hello".len();
        for (input, size, expected) in [
            (&HELLO[..], len, Ok(len)),
            (&HELLO[..16], 32, Ok(len)),
            (&HELLO[..15], 32, Err(Error(1))),
            (&HELLO[..], len - 1, Err(Error(3))),
            (&bad[..], 32, Err(Error(1))),
        ] {
            let mut initialized = vec![0; size];
            assert_eq!(d.zlib(input, &mut initialized), expected);
            let mut data = Vec::<u8>::with_capacity(size);
            let result = d.zlib_uninit(input, &mut data.spare_capacity_mut()[..size]);
            assert_eq!(result, expected);
            if let Ok(n) = result {
                assert!(n <= size);
                // SAFETY: zlib_uninit initialized this prefix on success.
                unsafe { data.set_len(n) };
                assert_eq!(data, initialized[..n]);
            } else {
                assert!(data.is_empty());
            }
        }
    }

    #[test]
    fn zlib_stream_and_its_errors() {
        let text = b"hello hello hello hello";
        let stream = &HELLO[..16];
        let mut d = Decompressor::new().unwrap();
        let mut out = [0xaau8; 32];
        assert_eq!(d.zlib(stream, &mut out), Ok(text.len()));
        assert_eq!(&out[..text.len()], text);
        // Trailing input is ignored. With an exact fit, guard the end of the output slice.
        out.fill(0xaa);
        assert_eq!(d.zlib(&HELLO, &mut out[..text.len()]), Ok(text.len()));
        assert_eq!(&out[..text.len()], text);
        assert!(out[text.len()..].iter().all(|&b| b == 0xaa));

        // Insufficient space, then bad data: cut short, a wrong checksum, no stream.
        assert_eq!(d.zlib(stream, &mut out[..text.len() - 1]), Err(Error(3)));
        assert_eq!(d.zlib(stream, &mut []), Err(Error(3)));
        assert_eq!(d.zlib(&stream[..15], &mut out), Err(Error(1)));
        assert_eq!(d.zlib(&stream[..5], &mut out), Err(Error(1)));
        let mut wrong = HELLO;
        wrong[15] ^= 1;
        assert_eq!(d.zlib(&wrong, &mut out), Err(Error(1)));
        assert_eq!(d.zlib(&[], &mut out), Err(Error(1)));
        assert_eq!(d.zlib(&[0; 16], &mut out), Err(Error(1)));
        // The decompressor is good for the next stream after an error.
        out.fill(0xaa);
        assert_eq!(d.zlib(stream, &mut out), Ok(text.len()));
        assert_eq!(&out[..text.len()], text);
    }

    #[test]
    fn deflate_stream_and_its_errors() {
        // Raw DEFLATE of 8193 'A's, plus trailing junk bytes.
        let raw = [
            0xed, 0xc1, 0x01, 0x0d, 0, 0, 0, 0xc2, 0xa0, 0x6c, 0xef, 0x5f, 0xca, 0x1c, 0x6e, 0x40,
            1, 0, 0, 0, 0, 0, 0, 0, 0xf7, 6, 0xde, 0xad, 0xbe,
        ];
        let mut d = Decompressor::new().unwrap();
        let mut out = vec![0xaau8; 8194];
        assert_eq!(d.deflate(&raw[..26], &mut out), Ok(8193));
        assert!(out[..8193].iter().all(|&b| b == b'A'));
        assert_eq!(out[8193], 0xaa);

        // Trailing input ignored with exact output length.
        let mut uninit = Vec::<u8>::with_capacity(8193);
        assert_eq!(d.deflate_uninit(&raw, &mut uninit.spare_capacity_mut()[..8193]), Ok(8193));
        // SAFETY: deflate_uninit initialized all 8193 bytes on Ok(8193).
        unsafe { uninit.set_len(8193) };
        assert!(uninit.iter().all(|&b| b == b'A'));

        // Empty raw DEFLATE block ([0x03, 0x00]).
        assert_eq!(d.deflate(&[0x03, 0x00], &mut []), Ok(0));
        assert_eq!(d.deflate_uninit(&[0x03, 0x00], &mut []), Ok(0));

        // Insufficient space, truncated, empty input, and invalid back-reference.
        assert_eq!(d.deflate(&raw[..26], &mut out[..8192]), Err(Error(3)));
        assert_eq!(d.deflate(&raw[..20], &mut out), Err(Error(1)));
        assert_eq!(d.deflate(&[], &mut out), Err(Error(1)));
        assert_eq!(d.deflate(&[0x43, 3, 0], &mut out), Err(Error(1)));

        // Decompressor stays usable after errors.
        assert_eq!(d.deflate(&raw[..26], &mut out[..8193]), Ok(8193));
    }

    #[test]
    #[ignore = "offline release benchmark, run with --ignored --nocapture"]
    fn decompress_benchmark() {
        let make_block = |size: usize, seed: u64| -> Vec<u8> {
            let mut state = seed;
            let mut buf = Vec::with_capacity(size);
            while buf.len() < size {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                if (state >> 60) < 9 {
                    let run = ((state >> 32) as usize % 24) + 4;
                    let pat = (state as u32).to_le_bytes();
                    for i in 0..run {
                        if buf.len() == size { break; }
                        buf.push(pat[i & 3]);
                    }
                } else {
                    for b in state.to_le_bytes() {
                        if buf.len() == size { break; }
                        buf.push(b);
                    }
                }
            }
            buf
        };

        let mut samples = Vec::new();
        for i in 0..16u64 {
            let size = if i % 2 == 0 { 64 * 1024 } else { 256 * 1024 };
            let raw = make_block(size, 0x9e37_79b9_7f4a_7c15 ^ i.wrapping_mul(0x517c_c1b7_2722_0a95));
            let bound = zlib_rs::compress_bound(raw.len());
            let mut zbuf = vec![0u8; bound];
            let zcfg = zlib_rs::DeflateConfig::new(6);
            let (zdata, rc) = zlib_rs::compress_slice(&mut zbuf, &raw, zcfg);
            assert_eq!(rc, zlib_rs::ReturnCode::Ok);
            let mut rbuf = vec![0u8; bound];
            let mut rcfg = zlib_rs::DeflateConfig::new(6);
            rcfg.window_bits = -15;
            let (rdata, rc) = zlib_rs::compress_slice(&mut rbuf, &raw, rcfg);
            assert_eq!(rc, zlib_rs::ReturnCode::Ok);
            samples.push((raw, zdata.to_vec(), rdata.to_vec()));
        }

        let corpus_bytes: usize = samples.iter().map(|(raw, _, _)| raw.len()).sum();
        let iters = (512 * 1024 * 1024) / corpus_bytes;
        let total_bytes = corpus_bytes * iters;
        let mut d = Decompressor::new().unwrap();
        let mut out = vec![0u8; 256 * 1024];

        // Verify bit-exact round-trip before timing.
        for (raw, zdata, rdata) in &samples {
            assert_eq!(d.zlib(zdata, &mut out[..raw.len()]), Ok(raw.len()));
            assert_eq!(&out[..raw.len()], raw.as_slice());
            assert_eq!(d.deflate(rdata, &mut out[..raw.len()]), Ok(raw.len()));
            assert_eq!(&out[..raw.len()], raw.as_slice());
        }

        let start = std::time::Instant::now();
        for _ in 0..iters {
            for (raw, zdata, _) in &samples {
                let got = d.zlib(zdata, &mut out[..raw.len()]).unwrap();
                debug_assert_eq!(got, raw.len());
                std::hint::black_box(&out[..got]);
            }
        }
        let z_elapsed = start.elapsed();

        let start = std::time::Instant::now();
        for _ in 0..iters {
            for (raw, _, rdata) in &samples {
                let got = d.deflate(rdata, &mut out[..raw.len()]).unwrap();
                debug_assert_eq!(got, raw.len());
                std::hint::black_box(&out[..got]);
            }
        }
        let r_elapsed = start.elapsed();

        let mib = total_bytes as f64 / (1024.0 * 1024.0);
        eprintln!(
            "zlib:    {mib:.0} MiB in {z_elapsed:?} ({:.1} MiB/s)",
            mib / z_elapsed.as_secs_f64()
        );
        eprintln!(
            "deflate: {mib:.0} MiB in {r_elapsed:?} ({:.1} MiB/s)",
            mib / r_elapsed.as_secs_f64()
        );
    }
}
