/// This algorithm computes the complex short-term Fourier transform (STFT) of a
/// complex array using the FFT algorithm. If the `negativeFrequencies` flag is set
/// on, the resulting fft has a size of (s/2)+1, where s is the size of the input
/// frame. Otherwise, output matches the input size.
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
pub struct Fftc<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Fftc<'a, crate::Initialized> {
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
    /// Sets the `negativeFrequencies` parameter.
    ///
    /// returns the full spectrum or just the positive frequencies
    pub fn negative_frequencies(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("negativeFrequencies", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Fftc<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Fftc {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Fftc<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input frame (complex)
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
    ) -> Result<FftcResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(FftcResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Fftc<'a, crate::Initialized> {
    type Output = Fftc<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("FFTC")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FftcResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FftcResult<'algorithm, 'result> {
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
