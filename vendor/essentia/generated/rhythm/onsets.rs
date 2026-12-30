/// This algorithm computes onset positions given various onset detection functions.
///
/// The main operations are:
///   - normalizing detection functions,
///   - summing detection functions into a global detection function,
///   - smoothing the global detection function,
///   - thresholding the global detection function for silence,
///   - finding the possible onsets using an adaptative threshold,
///   - cleaning operations on the vector of possible onsets,
///   - onsets time conversion.
///
/// Note:
///   - This algorithm has been optimized for a frameRate of 44100.0/512.0.
///   - At least one Detection function must be supplied at input.
///   - The number of weights must match the number of detection functions.
///
/// As mentioned above, the "frameRate" parameter expects a value of 44100/512 (the
/// default), but will work with other values, although the quality of the results
/// is not guaranteed then. An exception is also thrown if the input "detections"
/// matrix is empty. Finally, an exception is thrown if the size of the "weights"
/// input does not equal the first dimension of the "detections" matrix.
///
/// References:
///   [1] P. Brossier, J. P. Bello, and M. D. Plumbley, "Fast labelling of notes
///   in music signals,” in International Symposium on Music Information
///   Retrieval (ISMIR’04), 2004, pp. 331–336.
#[allow(dead_code)]
pub struct Onsets<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Onsets<'a, crate::Initialized> {
    /// Sets the `silenceThreshold` parameter.
    ///
    /// the threshold for silence
    pub fn silence_threshold(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("silenceThreshold", value)?;
        Ok(self)
    }
    /// Sets the `frameRate` parameter.
    ///
    /// frames per second
    pub fn frame_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("frameRate", value)?;
        Ok(self)
    }
    /// Sets the `delay` parameter.
    ///
    /// the number of frames used to compute the threshold--size of short-onset filter
    pub fn delay(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("delay", value)?;
        Ok(self)
    }
    /// Sets the `alpha` parameter.
    ///
    /// the proportion of the mean included to reject smaller peaks--filters very short
    /// onsets
    pub fn alpha(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("alpha", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Onsets<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Onsets {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Onsets<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `detections`: matrix containing onset detection functions--rows represent
    /// the values of different detection functions and columns represent different
    /// frames of audio (i.e. detections[i][j] represents the value of the ith detection
    /// function for the jth frame of audio)
    /// * `weights`: the weighting coefficicients for each detection function, must be
    /// the same as the first dimension of "detections"
    pub fn compute(
        &mut self,
        detections: impl crate::data::TryIntoDataContainer<crate::phantom::MatrixFloat>,
        weights: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<OnsetsResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("detections", detections)?;
        self.algorithm.set_input("weights", weights)?;
        Ok(OnsetsResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Onsets<'a, crate::Initialized> {
    type Output = Onsets<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Onsets")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct OnsetsResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> OnsetsResult<'algorithm, 'result> {
    /// Get the `onsets` output from the computation result.
    ///
    /// # Description
    ///
    /// the onset positions [s]
    pub fn onsets(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("onsets")?)
    }
}
