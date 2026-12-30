/// This algorithm resamples the input signal to the desired sampling rate.
///
/// The quality of conversion is documented in [3].
///
/// This algorithm is only supported if essentia has been compiled with Real=float,
/// otherwise it will throw an exception. It may also throw an exception if there is
/// an internal error in the SRC library during conversion.
///
/// References:
///   [1] Secret Rabbit Code, http://www.mega-nerd.com/SRC
///
///   [2] Resampling - Wikipedia, the free encyclopedia
///   http://en.wikipedia.org/wiki/Resampling
///
///   [3] http://www.mega-nerd.com/SRC/api_misc.html#Converters
#[allow(dead_code)]
pub struct Resample<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Resample<'a, crate::Initialized> {
    /// Sets the `outputSampleRate` parameter.
    ///
    /// the sampling rate of the output signal [Hz]
    pub fn output_sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("outputSampleRate", value)?;
        Ok(self)
    }
    /// Sets the `quality` parameter.
    ///
    /// the quality of the conversion, 0 for best quality, 4 for fast linear
    /// approximation
    pub fn quality(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("quality", value)?;
        Ok(self)
    }
    /// Sets the `inputSampleRate` parameter.
    ///
    /// the sampling rate of the input signal [Hz]
    pub fn input_sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inputSampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Resample<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Resample {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Resample<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ResampleResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ResampleResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Resample<'a, crate::Initialized> {
    type Output = Resample<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Resample")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ResampleResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ResampleResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the resampled signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
