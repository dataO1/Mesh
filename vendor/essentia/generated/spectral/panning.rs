/// This algorithm characterizes panorama distribution by comparing spectra from the
/// left and right channels. The panning coefficients are extracted by:
///
/// - determining the spatial location of frequency bins given left and right
/// channel spectra;
///
/// - computing panorama histogram weighted by the energy of frequency bins,
/// averaging it across frames and normalizing;
///
/// - converting the normalized histogram into panning coefficients (IFFT of the
/// log-histogram).
///
/// The resulting coefficients will show peaks on the initial bins for left panned
/// audio, and right panning will appear as peaks in the upper bins.
///
/// Since panning can vary very rapidly from one frame to the next, the
/// coefficients can be averaged over a time window of several frames by specifying
/// "averageFrames" parameter. If a single vector of panning coefficients for the
/// whole audio input is required, "averageFrames" should correspond to the length
/// of audio input. In standard mode, sequential runs of compute() method on each
/// frame are required for averaging across frames.
///
/// Application: music classification, in particular genre classification [2].
///
/// Note: At present time, the original algorithm has not been tested in multi-band
/// mode. That is, numBands must remain 1.
/// References:
///   [1] E. Gómez, P. Herrera, P. Cano, J. Janer, J. Serrà, J. Bonada,
///   S. El-Hajj, T. Aussenac, and G. Holmberg, "Music similarity systems and
///   methods using descriptors,” U.S. Patent WO 2009/0012022009.
///
///   [2] Guaus, E. (2009). Audio content processing for automatic music genre
///   classification: descriptors, databases, and classifiers. PhD Thesis.
#[allow(dead_code)]
pub struct Panning<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Panning<'a, crate::Initialized> {
    /// Sets the `numBands` parameter.
    ///
    /// number of mel bands
    pub fn num_bands(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numBands", value)?;
        Ok(self)
    }
    /// Sets the `sampleRate` parameter.
    ///
    /// audio sampling rate [Hz]
    pub fn sample_rate(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("sampleRate", value)?;
        Ok(self)
    }
    /// Sets the `numCoeffs` parameter.
    ///
    /// number of coefficients used to define the panning curve at each frame
    pub fn num_coeffs(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numCoeffs", value)?;
        Ok(self)
    }
    /// Sets the `warpedPanorama` parameter.
    ///
    /// if true, warped panorama is applied, having more resolution in the center area
    pub fn warped_panorama(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("warpedPanorama", value)?;
        Ok(self)
    }
    /// Sets the `panningBins` parameter.
    ///
    /// size of panorama histogram (in bins)
    pub fn panning_bins(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("panningBins", value)?;
        Ok(self)
    }
    /// Sets the `averageFrames` parameter.
    ///
    /// number of frames to take into account for averaging
    pub fn average_frames(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("averageFrames", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Panning<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Panning {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Panning<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum_left`: left channel's spectrum
    /// * `spectrum_right`: right channel's spectrum
    pub fn compute(
        &mut self,
        spectrum_left: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
        spectrum_right: impl crate::data::TryIntoDataContainer<
            crate::phantom::VectorFloat,
        >,
    ) -> Result<PanningResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum_left", spectrum_left)?;
        self.algorithm.set_input("spectrum_right", spectrum_right)?;
        Ok(PanningResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Panning<'a, crate::Initialized> {
    type Output = Panning<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Panning")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PanningResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PanningResult<'algorithm, 'result> {
    /// Get the `panningCoeffs` output from the computation result.
    ///
    /// # Description
    ///
    /// parameters that define the panning curve at each frame
    pub fn panning_coeffs(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::MatrixFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("panningCoeffs")?)
    }
}
