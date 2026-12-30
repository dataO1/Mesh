/// This algorithm computes the spectral centroid of a signal in time domain. A
/// first difference filter is applied to the input signal. Then the centroid is
/// computed by dividing the norm of the resulting signal by the norm of the input
/// signal. The centroid is given in hertz.
/// References:
///  [1] Udo Zölzer (2002). DAFX Digital Audio Effects pag.364-365
#[allow(dead_code)]
pub struct SpectralCentroidTime<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> SpectralCentroidTime<'a, crate::Initialized> {
    /// Sets the `sampleRate` parameter.
    ///
    /// sampling rate of the input spectrum [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        SpectralCentroidTime<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(SpectralCentroidTime {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> SpectralCentroidTime<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `array`: the input array
    pub fn compute(
        &mut self,
        array: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<SpectralCentroidTimeResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("array", array)?;
        Ok(SpectralCentroidTimeResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for SpectralCentroidTime<'a, crate::Initialized> {
    type Output = SpectralCentroidTime<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("SpectralCentroidTime")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct SpectralCentroidTimeResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> SpectralCentroidTimeResult<'algorithm, 'result> {
    /// Get the `centroid` output from the computation result.
    ///
    /// # Description
    ///
    /// the spectral centroid of the signal
    pub fn centroid(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("centroid")?)
    }
}
