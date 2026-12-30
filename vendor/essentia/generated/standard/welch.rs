///  This algorithm estimates the Power Spectral Density of the input signal using
/// the Welch's method [1].
///  The input should be fed with the overlapped audio frames. The algorithm stores
/// internally therequired past frames to compute each output. Call reset() to clear
/// the buffers. This implentation is based on Scipy [2]
///
/// References:
///   [1] The Welch's method - Wikipedia, the free encyclopedia,
/// https://en.wikipedia.org/wiki/Welch%27s_method
///   [2] https://docs.scipy.org/doc/scipy-0.14.0/reference/generated/
/// scipy.signal.welch.html
#[allow(dead_code)]
pub struct Welch<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Welch<'a, crate::Initialized> {
    /// Sets the `averagingFrames` parameter.
    ///
    /// amount of frames to average
    pub fn averaging_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("averagingFrames", value)?;
        Ok(self)
    }
    /// Sets the `fftSize` parameter.
    ///
    /// size of the FFT. Zero padding is added if this is larger the input frame size.
    pub fn fft_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("fftSize", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// the sampling rate of the audio signal [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `windowType` parameter.
    ///
    /// the window type
    pub fn window_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("windowType", value)?;
        Ok(self)
    }
    /// Sets the `frameSize` parameter.
    ///
    /// the expected size of the input audio signal (this is an optional parameter to
    /// optimize memory allocation)
    pub fn frame_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameSize", value)?;
        Ok(self)
    }
    /// Sets the `scaling` parameter.
    ///
    /// 'density' normalizes the result to the bandwidth while 'power' outputs the
    /// unnormalized power spectrum
    pub fn scaling(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("scaling", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Welch<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Welch {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Welch<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frame`: the input stereo audio signal
    pub fn compute(
        &mut self,
        frame: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<WelchResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frame", frame)?;
        Ok(WelchResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Welch<'a, crate::Initialized> {
    type Output = Welch<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Welch")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct WelchResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> WelchResult<'algorithm, 'result> {
    /// Get the `psd` output from the computation result.
    ///
    /// # Description
    ///
    /// Power Spectral Density [dB] or [dB/Hz]
    pub fn psd(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("psd")?)
    }
}
