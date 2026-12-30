/// This algorithm computes the positive complex short-term Fourier transform (STFT)
/// of an array using the FFT algorithm. The resulting fft has a size of (s/2)+1,
/// where s is the size of the input frame.
/// At the moment FFT can only be computed on frames which size is even and non
/// zero, otherwise an exception is thrown.
///
/// References:
///   [1] Fast Fourier transform - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Fft
///
///   [2] Fast Fourier Transform -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/FastFourierTransform.html
#[allow(dead_code)]
pub struct Fft<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Fft<'a, crate::Initialized> {
    /// Sets the `size` parameter.
    ///
    /// the expected size of the input frame. This is purely optional and only targeted
    /// at optimizing the creation time of the FFT object
    pub fn size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("size", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Fft<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Fft {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Fft<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input audio frame
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FftResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(FftResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Fft<'a, crate::Initialized> {
    type Output = Fft<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FFT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FftResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FftResult<'algorithm, 'result> {
    /// Get the `fft` output from the computation result.
    ///
    /// # Description
    ///
    /// the FFT of the input frame
    pub fn fft(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("fft")?)
    }
}
