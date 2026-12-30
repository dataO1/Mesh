/// This algorithm computes the "novelty curve" (Grosche & Müller, 2009) onset
/// detection function. The algorithm expects as an input a frame-wise sequence of
/// frequency-bands energies or spectrum magnitudes as originally proposed in [1]
/// (see FrequencyBands and Spectrum algorithms). Novelty in each band (or frequency
/// bin) is computed as a derivative between log-compressed energy (magnitude)
/// values in consequent frames. The overall novelty value is then computed as
/// a weighted sum that can be configured using 'weightCurve' parameter. The
/// resulting novelty curve can be used for beat tracking and onset detection (see
/// BpmHistogram and Onsets).
///
/// Notes:
///
/// - Recommended frame/hop size for spectrum computation is 2048/1024 samples (44.1
/// kHz sampling rate) [2].
/// - Log compression is applied with C=1000 as in [1].
/// - Frequency bands energies (see FrequencyBands) as well as bin magnitudes for
/// the whole spectrum can be used as an input. The implementation for the original
/// algorithm [2] works with spectrum bin magnitudes for which novelty functions are
/// computed separately and are then summarized into bands.
/// - In the case if 'weightCurve' is set to 'hybrid' a complex combination of flat,
/// quadratic, linear and inverse quadratic weight curves is used. It was reported
/// to improve performance of beat tracking in some informal in-house experiments
/// (Note: this information is probably outdated).
///
/// References:
///
/// 1. Grosche, P. & Müller, M. (2009). A mid-level representation for capturing
/// dominant tempo and pulse information in music recordings. International Society
/// for Music Information Retrieval Conference (ISMIR 2009).
///
/// 2. Tempogram Toolbox (Matlab implementation), http://resources.mpi%2Dinf.mpg.de/
/// MIR/tempogramtoolbox
///
#[allow(dead_code)]
pub struct NoveltyCurve<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> NoveltyCurve<'a, crate::Initialized> {
    /// Sets the `normalize` parameter.
    ///
    /// whether to normalize each band's energy
    pub fn normalize(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("normalize", value)?;
        Ok(self)
    }
    /// Sets the `weightCurve` parameter.
    ///
    /// vector containing the weights for each frequency band. Only if
    /// weightCurveType==supplied
    pub fn weight_curve(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weightCurve", value)?;
        Ok(self)
    }
    /// Sets the `frameRate` parameter.
    ///
    /// the sampling rate of the input audio
    pub fn frame_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameRate", value)?;
        Ok(self)
    }
    /// Sets the `weightCurveType` parameter.
    ///
    /// the type of weighting to be used for the bands novelty
    pub fn weight_curve_type(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("weightCurveType", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        NoveltyCurve<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(NoveltyCurve {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> NoveltyCurve<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `frequency_bands`: the frequency bands
    pub fn compute(
        &mut self,
        frequency_bands: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorVectorFloat,
        >,
    ) -> Result<NoveltyCurveResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("frequency_bands", frequency_bands)?;
        Ok(NoveltyCurveResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for NoveltyCurve<'a, crate::Initialized> {
    type Output = NoveltyCurve<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("NoveltyCurve")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct NoveltyCurveResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> NoveltyCurveResult<'algorithm, 'result> {
    /// Get the `novelty` output from the computation result.
    ///
    /// # Description
    ///
    /// the novelty curve as a single vector
    pub fn novelty(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("novelty")?)
    }
}
