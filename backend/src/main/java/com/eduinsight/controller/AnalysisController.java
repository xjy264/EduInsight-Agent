package com.eduinsight.controller;

import com.eduinsight.analysis.AnalysisService;
import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.ClassSummaryResponse;
import com.eduinsight.dto.StudentAnalysisResponse;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;
import java.util.Map;

@RestController
@RequestMapping("/api/analysis")
@RequiredArgsConstructor
public class AnalysisController {
    private final AnalysisService analysisService;

    @GetMapping("/students/{studentId}/exams/{examId}")
    public ApiResponse<StudentAnalysisResponse> studentAnalysis(@PathVariable Long studentId, @PathVariable Long examId) {
        return ApiResponse.ok(analysisService.analyzeStudentExam(studentId, examId));
    }

    @GetMapping("/classes")
    public ApiResponse<List<Map<String, String>>> classes() {
        return ApiResponse.ok(analysisService.listClasses());
    }

    @GetMapping("/exams/{examId}/class-summary")
    public ApiResponse<ClassSummaryResponse> classSummary(@PathVariable Long examId) {
        return ApiResponse.ok(analysisService.classSummary(examId));
    }
}
