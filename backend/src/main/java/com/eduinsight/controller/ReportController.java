package com.eduinsight.controller;

import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.ReportGenerateResponse;
import com.eduinsight.dto.ReportUpdateRequest;
import com.eduinsight.entity.LearningReport;
import com.eduinsight.report.ReportService;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequiredArgsConstructor
public class ReportController {
    private final ReportService reportService;

    @PostMapping("/api/reports/students/{studentId}/exams/{examId}/generate")
    public ApiResponse<ReportGenerateResponse> generate(@PathVariable Long studentId, @PathVariable Long examId) {
        return ApiResponse.ok(reportService.generate(studentId, examId));
    }

    @GetMapping("/api/reports/{reportId}")
    public ApiResponse<LearningReport> get(@PathVariable Long reportId) {
        return ApiResponse.ok(reportService.get(reportId));
    }

    @PutMapping("/api/reports/{reportId}")
    public ApiResponse<LearningReport> update(@PathVariable Long reportId, @Valid @RequestBody ReportUpdateRequest request) {
        return ApiResponse.ok(reportService.update(reportId, request));
    }

    @GetMapping("/api/students/{studentId}/reports")
    public ApiResponse<List<LearningReport>> listByStudent(@PathVariable Long studentId) {
        return ApiResponse.ok(reportService.listByStudent(studentId));
    }
}
