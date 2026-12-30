/// This algorithm calculates the inverse short-term Fourier transform (STFT) of
/// an array of complex values using the FFT algorithm. The resulting frame has a
/// size of (s-1)*2, where s is the size of the input fft frame. The inverse Fourier
/// transform is not defined for frames which size is less than 2 samples. Otherwise
/// an exception is thrown.
///
/// An exception is thrown if the input's size is not larger than 1.
///
/// References:
///   [1] Fast Fourier transform - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Fft
///
///   [2] Fast Fourier Transform -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/FastFourierTransform.html
#[allow(dead_code)]
pub struct Ifft<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Ifft<'a, crate::Initialized> {
    /// Sets the `normalize` parameter.
    ///
    /// whether to normalize the output by the FFT length.
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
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
    ) -> Result<Ifft<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Ifft {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Ifft<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `fft`: the input frame
    pub fn compute(
        &mut self,
        fft: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
    ) -> Result<IfftResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("fft", fft)?;
        Ok(IfftResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Ifft<'a, crate::Initialized> {
    type Output = Ifft<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("IFFT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct IfftResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> IfftResult<'algorithm, 'result> {
    /// Get the `frame` output from the computation result.
    ///
    /// # Description
    ///
    /// the IFFT of the input frame
    pub fn frame(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("frame")?)
    }
}
