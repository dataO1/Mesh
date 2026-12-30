/// This algorithm implements a 2nd order IIR band-pass filter. Because of its
/// dependence on IIR, IIR's requirements are inherited.
///
/// References:
///   [1] U. Zölzer, DAFX - Digital Audio Effects, 2nd edition, p. 55,
///   John Wiley & Sons, 2011
#[allow(dead_code)]
pub struct BandPass<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> BandPass<'a, crate::Initialized> {
    /// Sets the `cutoffFrequency` parameter.
    ///
    /// the cutoff frequency for the filter [Hz]
    pub fn cutoff_frequency(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("cutoffFrequency", value)?;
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
    /// Sets the `bandwidth` parameter.
    ///
    /// the bandwidth of the filter [Hz]
    pub fn bandwidth(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("bandwidth", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<BandPass<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(BandPass {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> BandPass<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<BandPassResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(BandPassResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for BandPass<'a, crate::Initialized> {
    type Output = BandPass<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("BandPass")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct BandPassResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> BandPassResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the filtered signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}
