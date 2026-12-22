use std::error::Error;
use std::fmt;

unsafe extern "C" {
    fn camphore_add_offset(
        input: *const u16,
        offset: u16,
        output: *mut u16,
        width: i32,
        height: i32,
    ) -> i32;
}

/// The error code that Halide returned. The message is in the system log.
#[derive(Debug, PartialEq)]
pub struct KernelError(i32);

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "kernel failed with Halide error {}", self.0)
    }
}

impl Error for KernelError {}

/// Panics if `input` is not a whole number of rows.
pub fn add_offset(input: &[u16], offset: u16, width: usize) -> Result<Vec<u16>, KernelError> {
    assert!(input.len().is_multiple_of(width), "incomplete row");
    let height = input.len() / width;
    let mut output = vec![0; input.len()];
    // SAFETY: both buffers hold width * height pixels, and they do not overlap.
    let code = unsafe {
        camphore_add_offset(
            input.as_ptr(),
            offset,
            output.as_mut_ptr(),
            width.try_into().expect("width fits in i32"),
            height.try_into().expect("height fits in i32"),
        )
    };
    if code == 0 {
        Ok(output)
    } else {
        Err(KernelError(code))
    }
}

#[cfg(test)]
mod tests {
    use super::{add_offset, camphore_add_offset};

    #[test]
    fn adds_the_offset_for_any_image_size() {
        for (width, height) in [(1, 1), (7, 3), (8, 2), (17, 17), (64, 48)] {
            let input: Vec<u16> = (0..width * height).map(|i| i as u16).collect();
            let expected: Vec<u16> = input.iter().map(|p| p + 100).collect();
            assert_eq!(add_offset(&input, 100, width), Ok(expected));
        }
    }

    #[test]
    fn result_stops_at_the_maximum() {
        assert_eq!(
            add_offset(&[65_435, 65_436, 65_535], 100, 3),
            Ok(vec![65_535; 3])
        );
    }

    #[test]
    fn a_failing_kernel_returns_its_error_code() {
        let (input, mut output) = ([0; 4], [0; 4]);
        // SAFETY: Halide rejects the negative width before it reads the buffers.
        let code = unsafe { camphore_add_offset(input.as_ptr(), 0, output.as_mut_ptr(), -4, 1) };
        assert!(code < 0);
    }
}
